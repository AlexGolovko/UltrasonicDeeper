//! TUSS4470 sonar: sends a burst and listens for its echo.

use std::error::Error;
use std::time::{Duration, Instant};

use esp_idf_hal::adc::continuous::{
    config::Config as AdcConfig, AdcDriver, AdcMeasurement, Attenuated,
};
use esp_idf_hal::adc::ADC1;
use esp_idf_hal::rmt::config::{TransmitConfig, TxChannelConfig};
use esp_idf_hal::rmt::{
    encoder::CopyEncoder, PinState, Pulse, PulseTicks, Symbol, TxChannelDriver,
};
use esp_idf_hal::spi::{self, SpiDeviceDriver, SpiDriver, SPI2};
use esp_idf_hal::units::Hertz;
use esp_idf_svc::sys::{self, esp, EspError};
use sonar_firmware::echo::{SAMPLES, SAMPLE_MICROS};
use sonar_firmware::tuss;

use crate::pins::SonarPins;

/// Pulses of 200 kHz in one burst.
const PULSES: u8 = 20;

/// Transmit voltage register. Its answer also shows if the chip works.
const VOLTAGE: u8 = 0x16;
const VOLTAGE_19V: u8 = 0x0E;

/// Settings of the chip: register, value. It forgets them when it loses power.
const SETTINGS: [(u8, u8); 7] = [
    (0x10, 0x1D), // band-pass filter 196.78 kHz, the nearest step to 200
    (0x11, 0x00), // filter width: Q = 4
    (0x12, 0x00), // logarithmic amplifier: factory settings
    (0x13, 0x00), // echo output up to 3.3 V, first amplifier x15
    (VOLTAGE, VOLTAGE_19V),
    (0x1A, PULSES),
    (0x14, 0x03), // last: the burst starts with the clock on IO2
];

pub struct Sonar {
    chip: SpiDeviceDriver<'static, SpiDriver<'static>>,
    burst: TxChannelDriver<'static>,
    adc: AdcDriver<'static>,
    samples: Vec<u16>,
    /// The chip has its settings and worked the last time.
    ready: bool,
    /// The last burst had its full voltage.
    full_voltage: bool,
}

impl Sonar {
    pub fn new(spi: SPI2<'static>, adc: ADC1<'static>, pins: SonarPins) -> Result<Self, EspError> {
        let chip = SpiDeviceDriver::new_single(
            spi,
            pins.clock,
            pins.to_chip,
            Some(pins.from_chip),
            Some(pins.select),
            &spi::config::DriverConfig::new(),
            &spi::config::Config::new()
                .baudrate(Hertz(500_000))
                .data_mode(spi::config::MODE_1),
        )?;
        // The chip wants the pin high between bursts, but RMT rests low: so it is inverted.
        let burst = TxChannelDriver::new(
            pins.burst,
            &TxChannelConfig {
                resolution: Hertz(10_000_000),
                invert_out: true,
                ..Default::default()
            },
        )?;
        // Room for 6,000 samples, more than one window, so nothing can get lost.
        let config = AdcConfig::new()
            .sample_freq(Hertz(1_000_000 / SAMPLE_MICROS))
            .frame_measurements(250)
            .frames_count(24);
        Ok(Self {
            chip,
            burst,
            adc: AdcDriver::new(adc, &config, Attenuated::db12(pins.echo))?,
            samples: Vec::with_capacity(SAMPLES),
            ready: false,
            full_voltage: true,
        })
    }

    /// Sends one burst and returns the samples from its start on.
    /// After an error, the next call sets the chip up again.
    pub fn ping(&mut self) -> Result<&[u16], Box<dyn Error>> {
        if !self.ready {
            self.set_up()?;
        }
        self.ready = false;
        self.adc.start()?;
        let result = self.burst_and_listen();
        self.adc.stop()?;
        esp!(unsafe { sys::adc_continuous_flush_pool(self.adc.handle()) })?;
        result?;
        // One read finds a missing chip, lost settings and a failed burst.
        let answer = self.transfer(tuss::read(VOLTAGE))?;
        tuss::check_working(answer, VOLTAGE_19V)?;
        let full_voltage = tuss::voltage_ready(answer);
        if full_voltage != self.full_voltage {
            log::warn!("sonar transmit voltage reached: {full_voltage}");
            self.full_voltage = full_voltage;
        }
        self.ready = true;
        Ok(&self.samples)
    }

    fn set_up(&mut self) -> Result<(), Box<dyn Error>> {
        for (register, value) in SETTINGS {
            self.transfer(tuss::write(register, value))?;
            tuss::check_value(self.transfer(tuss::read(register))?, value)?;
        }
        // The burst capacitors (20 uF at 10 mA) need up to about 40 ms to reach 19 V.
        std::thread::sleep(Duration::from_millis(50));
        Ok(())
    }

    fn transfer(&mut self, mut frame: [u8; 2]) -> Result<[u8; 2], EspError> {
        self.chip.transfer_in_place(&mut frame)?;
        Ok(frame)
    }

    fn burst_and_listen(&mut self) -> Result<(), EspError> {
        let started = Instant::now();
        // 2.5 us + 2.5 us = 200 kHz.
        let half = PulseTicks::new(25)?;
        let period = Symbol::new(
            Pulse::new(PinState::High, half),
            Pulse::new(PinState::Low, half),
        );
        // The chip counts from one falling edge to the next, so the last pulse needs one more.
        let clock = [period; PULSES as usize + 1];
        let encoder = CopyEncoder::new()?;
        let mut before_burst = started.elapsed().as_micros() as usize / SAMPLE_MICROS as usize;
        self.burst
            .send_and_wait(encoder, &clock, &TransmitConfig::default())?;
        let sent = started.elapsed();

        self.samples.clear();
        let mut block = [AdcMeasurement::new(); 250];
        while self.samples.len() < SAMPLES {
            let count = self.adc.read(&mut block, 100)?;
            let skip = before_burst.min(count);
            before_burst -= skip;
            self.samples
                .extend(block[skip..count].iter().map(|s| s.data()));
        }
        self.samples.truncate(SAMPLES);
        // Normally the same every time. A jump of 100 us can move the depth by 7 cm.
        log::debug!("burst sent {} us after the start", sent.as_micros());
        Ok(())
    }
}
