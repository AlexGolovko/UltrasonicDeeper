//! Pins of the `hardcore-sonar` 0.5 board. The full table is in `hardware/hardware-spec.md`.
//! Not used, so not touched: 9 BOOT and 21 (to the GPS, which needs no commands).

use esp_idf_hal::gpio::{
    Gpio0, Gpio1, Gpio10, Gpio2, Gpio20, Gpio3, Gpio4, Gpio5, Gpio6, Gpio7, Gpio8, Pins,
};

/// Number of the `power` pin, to release it when the start failed.
pub const POWER: i32 = 0;

pub struct Board {
    /// High keeps the float switched on.
    pub power: Gpio0<'static>,
    /// Half of the battery voltage.
    pub battery: Gpio1<'static>,
    pub sonar: SonarPins,
    /// DS18B20 data.
    pub temperature: Gpio4<'static>,
    /// Red LED, high = lit.
    pub led: Gpio10<'static>,
    /// Text from the GPS.
    pub gps: Gpio20<'static>,
}

/// Pins of the TUSS4470.
pub struct SonarPins {
    /// Burst clock, IO2 on the chip.
    pub burst: Gpio2<'static>,
    /// Echo signal, VOUT on the chip.
    pub echo: Gpio3<'static>,
    /// SPI, SDO on the chip.
    pub from_chip: Gpio5<'static>,
    /// SPI, SCLK on the chip.
    pub clock: Gpio6<'static>,
    /// SPI, SDI on the chip.
    pub to_chip: Gpio7<'static>,
    /// SPI, NCS on the chip.
    pub select: Gpio8<'static>,
}

impl Board {
    pub fn new(pins: Pins) -> Self {
        Self {
            power: pins.gpio0,
            battery: pins.gpio1,
            sonar: SonarPins {
                burst: pins.gpio2,
                echo: pins.gpio3,
                from_chip: pins.gpio5,
                clock: pins.gpio6,
                to_chip: pins.gpio7,
                select: pins.gpio8,
            },
            temperature: pins.gpio4,
            led: pins.gpio10,
            gps: pins.gpio20,
        }
    }
}
