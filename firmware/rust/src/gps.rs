//! Position from the GPS, which sends text lines by itself, once a second.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use esp_idf_hal::delay::TickType;
use esp_idf_hal::gpio::{AnyIOPin, Gpio20};
use esp_idf_hal::uart::{config::Config, UartRxDriver, UART1};
use esp_idf_hal::units::Hertz;
use esp_idf_svc::sys::EspError;
use sonar_firmware::nmea::{parse_gga, Gga, Position};

/// Without a new position for this long, the last one is dropped.
const MAX_AGE: Duration = Duration::from_secs(5);
/// The longest line that the standard allows is 82 characters.
const MAX_LINE: usize = 120;

/// The latest position, `None` without a fix.
pub type Latest = Arc<Mutex<Option<Position>>>;

pub fn start(uart: UART1<'static>, pin: Gpio20<'static>) -> Latest {
    let latest = Latest::default();
    let result = latest.clone();
    let thread = std::thread::Builder::new()
        .name("gps".into())
        .stack_size(6 * 1024)
        .spawn(move || match open(uart, pin) {
            Ok(port) => run(&port, &latest),
            Err(e) => log::error!("GPS port failed: {e}"),
        });
    if let Err(e) = thread {
        log::error!("GPS thread failed: {e}");
    }
    result
}

fn open(uart: UART1<'static>, pin: Gpio20<'static>) -> Result<UartRxDriver<'static>, EspError> {
    let config = Config::new().baudrate(Hertz(115_200));
    UartRxDriver::new(uart, pin, None::<AnyIOPin>, None::<AnyIOPin>, &config)
}

fn run(port: &UartRxDriver, latest: &Mutex<Option<Position>>) {
    let timeout = TickType::from(Duration::from_secs(1)).ticks();
    let mut line = Vec::new();
    let mut last_fix = Instant::now();
    loop {
        let mut block = [0; 64];
        // An error here is almost always a timeout: the GPS is silent.
        let count = port.read(&mut block, timeout).unwrap_or(0);
        for byte in &block[..count] {
            if *byte != b'\n' {
                if line.len() < MAX_LINE {
                    line.push(*byte);
                }
                continue;
            }
            let text = String::from_utf8_lossy(&line);
            if let Some(gga) = parse_gga(&text) {
                log::debug!("GPS: {}", text.trim());
                match gga {
                    Gga::Fix(position) => {
                        last_fix = Instant::now();
                        set(latest, Some(position));
                    }
                    Gga::NoFix => set(latest, None),
                }
            }
            line.clear();
        }
        if last_fix.elapsed() > MAX_AGE {
            set(latest, None);
        }
    }
}

fn set(latest: &Mutex<Option<Position>>, position: Option<Position>) {
    let old = std::mem::replace(&mut *latest.lock().unwrap(), position);
    if old.is_some() != position.is_some() {
        let state = if position.is_some() { "found" } else { "lost" };
        log::info!("GPS position {state}");
    }
}
