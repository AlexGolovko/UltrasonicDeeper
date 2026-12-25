//! Test only: can the chip sample at full speed and run Wi-Fi without losses?
//!
//! Ten times a second it samples GPIO3 for 27 ms and sends the block to `/samples`:
//! the block number (4 bytes) and 2,250 samples (2 bytes each), lowest byte first.
//! `check_samples.py` on the Mac looks for gaps.

use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use esp_idf_hal::adc::continuous::{config::Config, AdcDriver, AdcMeasurement, Attenuated};
use esp_idf_hal::adc::ADC1;
use esp_idf_hal::gpio::Gpio3;
use esp_idf_hal::units::Hertz;
use esp_idf_svc::sys::{self, esp, EspError};

const SAMPLES: usize = 2250;
const PERIOD: Duration = Duration::from_millis(100);

static OVERFLOWS: AtomicU32 = AtomicU32::new(0);

unsafe extern "C" fn on_overflow(
    _: sys::adc_continuous_handle_t,
    _: *const sys::adc_continuous_evt_data_t,
    _: *mut c_void,
) -> bool {
    OVERFLOWS.fetch_add(1, Ordering::Relaxed);
    false
}

pub fn start(adc: ADC1<'static>, pin: Gpio3<'static>) {
    std::thread::Builder::new()
        .name("sampling".into())
        .stack_size(8 * 1024)
        .spawn(move || {
            if let Err(e) = run(adc, pin) {
                log::error!("sampling test stopped: {e}");
            }
        })
        .unwrap();
}

fn run(adc: ADC1<'static>, pin: Gpio3<'static>) -> Result<(), EspError> {
    let config = Config::new()
        .sample_freq(Hertz(83_333))
        .frame_measurements(250)
        .frames_count(12);
    let mut adc = AdcDriver::new(adc, &config, Attenuated::db12(pin))?;
    let callbacks = sys::adc_continuous_evt_cbs_t {
        on_conv_done: None,
        on_pool_ovf: Some(on_overflow),
    };
    esp!(unsafe {
        sys::adc_continuous_register_event_callbacks(adc.handle(), &callbacks, std::ptr::null_mut())
    })?;

    let mut samples = vec![AdcMeasurement::new(); SAMPLES];
    let mut next = Instant::now();
    for number in 0u32.. {
        let mut filled = 0;
        adc.start()?;
        while filled < SAMPLES {
            filled += adc.read(&mut samples[filled..], 100)?;
        }
        adc.stop()?;
        esp!(unsafe { sys::adc_continuous_flush_pool(adc.handle()) })?;

        let mut block = number.to_le_bytes().to_vec();
        block.extend(samples.iter().flat_map(|s| s.data().to_le_bytes()));
        crate::server::send_samples(&block);

        if number % 100 == 0 {
            let overflows = OVERFLOWS.load(Ordering::Relaxed);
            log::info!("sampling test: block {number}, {overflows} overflows");
        }
        next += PERIOD;
        std::thread::sleep(next.saturating_duration_since(Instant::now()));
    }
    Ok(())
}
