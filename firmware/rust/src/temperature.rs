//! DS18B20 water temperature. A reading takes 750 ms, so it has its own thread.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use esp_idf_hal::gpio::Gpio4;
use esp_idf_hal::onewire::OWDriver;
use esp_idf_svc::sys::EspError;
use sonar_firmware::decode_ds18b20;

// There is only one sensor, so it is not addressed by its number.
const SKIP_ROM: u8 = 0xCC;
const CONVERT: u8 = 0x44;
const READ: u8 = 0xBE;

/// Bad readings in a row before the sensor counts as missing.
const MAX_FAILURES: u32 = 3;

/// The latest temperature in °C, `None` while the sensor is missing.
pub type Latest = Arc<Mutex<Option<f32>>>;

pub fn start(pin: Gpio4<'static>) -> Latest {
    let latest = Latest::default();
    let result = latest.clone();
    let thread = std::thread::Builder::new()
        .name("temperature".into())
        .stack_size(6 * 1024)
        .spawn(move || match OWDriver::new(pin) {
            Ok(bus) => run(&bus, &latest),
            Err(e) => log::error!("temperature sensor port failed: {e}"),
        });
    if let Err(e) = thread {
        log::error!("temperature thread failed: {e}");
    }
    result
}

fn run(bus: &OWDriver, latest: &Mutex<Option<f32>>) {
    let mut failures = 0;
    loop {
        match read(bus) {
            Ok(Some(value)) => {
                if latest.lock().unwrap().replace(value).is_none() {
                    log::info!("temperature sensor found: {value} °C");
                }
                failures = 0;
            }
            error => {
                failures += 1;
                if failures == MAX_FAILURES {
                    log::error!("temperature sensor missing, last result: {error:?}");
                    *latest.lock().unwrap() = None;
                }
            }
        }
        std::thread::sleep(Duration::from_secs(if failures < MAX_FAILURES {
            1
        } else {
            10
        }));
    }
}

/// `Ok(None)` means that the data was damaged on the way.
fn read(bus: &OWDriver) -> Result<Option<f32>, EspError> {
    bus.reset()?;
    bus.write(&[SKIP_ROM, CONVERT])?;
    std::thread::sleep(Duration::from_millis(800));
    bus.reset()?;
    bus.write(&[SKIP_ROM, READ])?;
    let mut data = [0; 9];
    bus.read(&mut data)?;
    // 85 °C is what the sensor reports after power-up, before it has measured.
    Ok(decode_ds18b20(&data).filter(|value| *value != 85.0))
}
