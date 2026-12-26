//! Battery voltage on GPIO1, through a divider that halves it.

use std::time::{Duration, Instant};

use esp_idf_hal::adc::attenuation::DB_12;
use esp_idf_hal::adc::oneshot::config::{AdcChannelConfig, Calibration};
use esp_idf_hal::adc::oneshot::{AdcChannelDriver, AdcDriver};
use esp_idf_hal::adc::{ADC1, ADCCH1, ADCU1};
use esp_idf_hal::gpio::Gpio1;
use esp_idf_svc::sys::EspError;

const PERIOD: Duration = Duration::from_secs(60);
/// After a failed reading.
const RETRY: Duration = Duration::from_secs(5);
const DIVIDER: f32 = 2.0;

pub struct Battery {
    pin: AdcChannelDriver<'static, ADCCH1<ADCU1>, AdcDriver<'static, ADCU1>>,
    next: Instant,
}

impl Battery {
    pub fn new(adc: ADC1<'static>, pin: Gpio1<'static>) -> Result<Self, EspError> {
        let config = AdcChannelConfig {
            attenuation: DB_12,
            calibration: Calibration::Curve,
            ..Default::default()
        };
        Ok(Self {
            pin: AdcChannelDriver::new(AdcDriver::new(adc)?, pin, &config)?,
            next: Instant::now(),
        })
    }

    /// Volts, once a minute. In between, and when reading fails, `None`.
    /// With USB plugged in, this is the USB voltage (about 5 V).
    pub fn poll(&mut self) -> Option<f32> {
        if Instant::now() < self.next {
            return None;
        }
        self.next = Instant::now() + PERIOD;
        match self.pin.read() {
            Ok(millivolts) => {
                let volts = f32::from(millivolts) / 1000.0 * DIVIDER;
                log::info!("battery: {volts:.2} V");
                Some(volts)
            }
            Err(e) => {
                log::error!("battery reading failed: {e}");
                self.next = Instant::now() + RETRY;
                None
            }
        }
    }
}
