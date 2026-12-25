//! Pins of the `hardcore-sonar` 0.5 board. The full table is in `hardware/hardware-spec.md`.
//! Not used yet, so not touched: 1 battery, 2 and 5-8 sonar chip, 9 BOOT, 20 and 21 GPS.

use esp_idf_hal::gpio::{Gpio0, Gpio10, Gpio4, Pins};

pub struct Board {
    /// High keeps the float switched on.
    pub power: Gpio0<'static>,
    /// Echo signal, read by the sampling test only.
    #[cfg(feature = "sampling-test")]
    pub echo: esp_idf_hal::gpio::Gpio3<'static>,
    /// DS18B20 data.
    pub temperature: Gpio4<'static>,
    /// Red LED, high = lit.
    pub led: Gpio10<'static>,
}

impl Board {
    pub fn new(pins: Pins) -> Self {
        Self {
            power: pins.gpio0,
            #[cfg(feature = "sampling-test")]
            echo: pins.gpio3,
            temperature: pins.gpio4,
            led: pins.gpio10,
        }
    }
}
