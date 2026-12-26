//! Firmware of the float, `hardcore-sonar` 0.5. This file only connects the modules.

mod battery;
mod gps;
mod logs;
mod pins;
#[cfg(feature = "sampling-test")]
mod sampling;
mod server;
#[cfg_attr(feature = "sampling-test", allow(dead_code))]
mod sonar;
mod temperature;

use std::error::Error;
use std::time::{Duration, Instant};

use esp_idf_hal::adc::ADC1;
use esp_idf_hal::gpio::{Output, PinDriver};
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_hal::reset::ResetReason;
use esp_idf_svc::sys::{self, EspError};
use sonar_firmware::echo;
use sonar_firmware::power::SwitchOff;
use sonar_firmware::reading::{self, Reading};

/// Version and git commit of this build.
pub const VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), " (", env!("COMMIT"), ")");

const FRAME_PERIOD: Duration = Duration::from_millis(200);
/// Frames between LED changes while waiting for a client: 1 s on, 1 s off.
const WAITING_BLINK: u32 = 5;

type Power = PinDriver<'static, Output>;

fn main() {
    if let Err(e) = run() {
        log::error!("start failed: {e}, switching off in 5 s (on USB: restarting)");
        std::thread::sleep(Duration::from_secs(5));
        // On battery this switches the float off, so a lasting error cannot empty the cells.
        unsafe { sys::gpio_set_level(pins::POWER, 0) };
        std::thread::sleep(Duration::from_secs(1));
        unsafe { sys::esp_restart() };
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    // First of all: this keeps the float switched on after the touch pad is released.
    let peripherals = Peripherals::take()?;
    let board = pins::Board::new(peripherals.pins);
    let power = PinDriver::output(board.power)?;
    // Dropping the driver, for example after an error, would switch the float off.
    let power: &'static mut Power = Box::leak(Box::new(power));
    power.set_high()?;

    sys::link_patches();
    let mut led = PinDriver::output(board.led)?;
    led.set_high()?;
    logs::start()?;
    log::info!(
        "sonar firmware {VERSION}, last restart: {:?}, free memory: {} bytes",
        ResetReason::get(),
        free_memory(),
    );

    let temperature = temperature::start(board.temperature);
    let position = gps::start(peripherals.uart1, board.gps);
    // The battery and the sonar share ADC1. This is safe: ESP-IDF lets both drivers stay open,
    // and the loop below uses them one after the other.
    let mut battery = battery::Battery::new(unsafe { ADC1::steal() }, board.battery)?;
    #[cfg(not(feature = "sampling-test"))]
    let mut sonar = sonar::Sonar::new(peripherals.spi2, peripherals.adc1, board.sonar)?;
    #[cfg(feature = "sampling-test")]
    sampling::start(peripherals.adc1, board.sonar.echo);
    let server = server::start(peripherals.modem)?;

    let mut volts = 0.0;
    let mut sonar_error = String::new();
    let mut switch_off = SwitchOff::new(Instant::now());
    let mut next = Instant::now();
    for frame in 0u32.. {
        let start = Instant::now();
        #[cfg(not(feature = "sampling-test"))]
        let result = sonar.ping();
        #[cfg(feature = "sampling-test")]
        let result: Result<&[u16], Box<dyn Error>> = Err("off during the sampling test".into());
        let samples = result.as_ref().ok().copied();
        let sonar_reading = to_reading(result, &mut sonar_error);
        if let Some(new) = battery.poll() {
            volts = new;
            switch_off.battery_read(new);
        }
        let reading = Reading {
            sonar: sonar_reading,
            battery: volts,
            temperature: *temperature.lock().unwrap(),
            position: *position.lock().unwrap(),
        };

        let clients = server.client_count();
        if clients > 0 {
            switch_off.client_seen(Instant::now());
            server.send(&reading.to_json());
            if let Some(samples) = samples {
                server.send_raw(samples);
            }
            led.toggle()?;
        } else if frame % WAITING_BLINK == 0 {
            led.toggle()?;
        }
        log::debug!(
            "reading {} to {clients} clients in {} us, free memory: {} bytes",
            reading.summary(),
            start.elapsed().as_micros(),
            free_memory(),
        );

        if let Some(reason) = switch_off.reason(Instant::now()) {
            log::warn!("switching off: {reason}");
            cut_power(power)?;
            switch_off = SwitchOff::new(Instant::now());
        }

        // After a slow send, go on from now instead of catching up with a burst.
        next = (next + FRAME_PERIOD).max(Instant::now());
        std::thread::sleep(next - Instant::now().min(next));
    }
    Ok(())
}

/// Finds the depth. An error is logged once, not in every frame.
fn to_reading(result: Result<&[u16], Box<dyn Error>>, last_error: &mut String) -> reading::Sonar {
    let error = result
        .as_ref()
        .err()
        .map_or(String::new(), |e| e.to_string());
    if error != *last_error {
        if error.is_empty() {
            log::info!("sonar works again");
        } else {
            log::error!("sonar: {error}");
        }
        *last_error = error;
    }
    match result {
        Ok(samples) => reading::Sonar::Works {
            depth: echo::find_depth(samples),
            echo: echo::encode(samples),
        },
        Err(_) => reading::Sonar::Broken,
    }
}

/// Returns only if USB keeps the float running.
fn cut_power(power: &mut Power) -> Result<(), EspError> {
    power.set_low()?;
    std::thread::sleep(Duration::from_secs(5));
    log::info!("still running, so USB is plugged in: going on");
    power.set_high()
}

fn free_memory() -> u32 {
    unsafe { sys::esp_get_free_heap_size() }
}
