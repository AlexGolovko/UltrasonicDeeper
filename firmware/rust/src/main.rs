//! Firmware of the float, `hardcore-sonar` 0.5.

mod logs;
mod pins;
#[cfg(feature = "sampling-test")]
mod sampling;
mod server;
mod temperature;

use std::error::Error;
use std::time::{Duration, Instant};

use esp_idf_hal::gpio::PinDriver;
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_hal::reset::ResetReason;
use esp_idf_svc::sys;
use sonar_firmware::Reading;

const FRAME_PERIOD: Duration = Duration::from_millis(200);
/// Frames between LED changes while waiting for a client: 1 s on, 1 s off.
const WAITING_BLINK: u32 = 5;

fn main() {
    if let Err(e) = run() {
        log::error!("start failed: {e}, restarting in 5 s");
        std::thread::sleep(Duration::from_secs(5));
        unsafe { sys::esp_restart() };
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    // First of all: this keeps the float switched on after the touch pad is released.
    let peripherals = Peripherals::take()?;
    let board = pins::Board::new(peripherals.pins);
    let mut power = PinDriver::output(board.power)?;
    power.set_high()?;
    // Dropping the driver would release the pin and switch the float off.
    std::mem::forget(power);

    sys::link_patches();
    let mut led = PinDriver::output(board.led)?;
    led.set_high()?;
    logs::start()?;
    log::info!(
        "sonar firmware {}, last restart: {:?}, free memory: {} bytes",
        env!("CARGO_PKG_VERSION"),
        ResetReason::get(),
        free_memory(),
    );

    let temperature = temperature::start(board.temperature);
    let server = server::start(peripherals.modem)?;
    #[cfg(feature = "sampling-test")]
    sampling::start(peripherals.adc1, board.echo);

    let mut next = Instant::now();
    for frame in 0u32.. {
        let start = Instant::now();
        let reading = Reading::no_depth(*temperature.lock().unwrap());
        let json = reading.to_json();
        let clients = server.client_count();
        if clients > 0 {
            server.send(&json);
            led.toggle()?;
        } else if frame % WAITING_BLINK == 0 {
            led.toggle()?;
        }
        log::debug!(
            "reading {json} to {clients} clients in {} us, free memory: {} bytes",
            start.elapsed().as_micros(),
            free_memory(),
        );

        // After a slow send, go on from now instead of catching up with a burst.
        next = (next + FRAME_PERIOD).max(Instant::now());
        std::thread::sleep(next - Instant::now().min(next));
    }
    Ok(())
}

fn free_memory() -> u32 {
    unsafe { sys::esp_get_free_heap_size() }
}
