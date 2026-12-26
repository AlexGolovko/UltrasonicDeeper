//! Collects log lines from our code and from ESP-IDF, and sends them to USB and to `/logs`.
//!
//! A log call only adds a line to a buffer in memory. One thread writes them out. If USB or
//! Wi-Fi is too slow, the oldest lines are lost and the loss is logged. Logging never waits.

use std::ffi::{c_char, c_int, CStr};
use std::io::Write;
use std::sync::Mutex;
use std::time::Duration;

use esp_idf_svc::http::server::ws::EspHttpWsDetachedSender;
use esp_idf_svc::sys;
use esp_idf_svc::ws::FrameType;
use log::{Level, LevelFilter, Log, Metadata, Record};
use sonar_firmware::log_buffer::LogBuffer;

const BUFFER_BYTES: usize = 32 * 1024;
/// Small enough to fit into the network buffer of a client that `can_send` accepts.
const CHUNK_BYTES: usize = 1024;

static BUFFER: Mutex<LogBuffer> = Mutex::new(LogBuffer::new(BUFFER_BYTES));
/// A new `/logs` client, until the log thread picks it up.
static NEW_READER: Mutex<Option<EspHttpWsDetachedSender>> = Mutex::new(None);

struct Logger;

impl Log for Logger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        // At debug level this library prints the Wi-Fi password.
        metadata.level() <= Level::Info || !metadata.target().starts_with("esp_idf_svc::wifi")
    }

    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            // Same format as ESP-IDF's own lines: level, milliseconds since start, source.
            let level = &record.level().as_str()[..1];
            let time = unsafe { sys::esp_log_timestamp() };
            let line = format!("{level} ({time}) {}: {}\n", record.target(), record.args());
            BUFFER.lock().unwrap().push(line);
        }
    }

    fn flush(&self) {}
}

extern "C" {
    fn vsnprintf(buf: *mut c_char, len: usize, format: *const c_char, args: sys::va_list) -> c_int;
}

/// ESP-IDF calls this for each of its own log lines.
unsafe extern "C" fn esp_idf_line(format: *const c_char, args: sys::va_list) -> c_int {
    let mut line = [0u8; 256];
    let length = vsnprintf(line.as_mut_ptr().cast(), line.len(), format, args);
    if let Ok(text) = CStr::from_bytes_until_nul(&line) {
        let mut text = text.to_string_lossy().into_owned();
        if !text.ends_with('\n') {
            text.push('\n'); // the line was too long and got cut
        }
        BUFFER.lock().unwrap().push(text);
    }
    length
}

pub fn start() -> std::io::Result<()> {
    log::set_logger(&Logger).unwrap();
    log::set_max_level(LevelFilter::Debug);
    unsafe {
        // The web server prints debug lines for every message it sends. Sending those to `/logs`
        // would create new ones without end.
        for tag in [
            c"httpd",
            c"httpd_sess",
            c"httpd_txrx",
            c"httpd_parse",
            c"httpd_uri",
            c"httpd_ws",
        ] {
            sys::esp_log_level_set(tag.as_ptr(), sys::esp_log_level_t_ESP_LOG_INFO);
        }
        sys::esp_log_set_vprintf(Some(esp_idf_line));
    }
    std::thread::Builder::new()
        .name("logs".into())
        .stack_size(6 * 1024)
        .spawn(write_out)?;
    Ok(())
}

/// Sends the log to this client from now on. It replaces the previous one.
pub fn set_reader(client: EspHttpWsDetachedSender) {
    *NEW_READER.lock().unwrap() = Some(client);
}

fn write_out() {
    let mut usb_next = 0;
    let mut reader: Option<(EspHttpWsDetachedSender, u64)> = None;
    loop {
        let usb = next_chunk(&mut usb_next, "USB");
        // Nobody may be listening on USB, that is not an error.
        let _ = std::io::stdout().write_all(usb.as_bytes());
        let mut idle = usb.is_empty();

        let new_reader = NEW_READER.lock().unwrap().take();
        if let Some(new) = new_reader {
            if let Some((old, _)) = reader.replace((new, 0)) {
                crate::server::close(old.session());
            }
        }
        if let Some((client, next)) = &mut reader {
            if client.is_closed() {
                reader = None;
            } else if can_send(client.session()) {
                let text = next_chunk(next, "/logs");
                if !text.is_empty() {
                    idle = false;
                    if client
                        .send(FrameType::Text(false), text.as_bytes())
                        .is_err()
                    {
                        crate::server::close(client.session());
                        reader = None;
                    }
                }
            }
        }
        if idle {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

/// Reads the next lines for one reader, and logs how many it missed.
fn next_chunk(next: &mut u64, reader: &str) -> String {
    let first_read = *next == 0;
    let (text, new_next, dropped) = BUFFER.lock().unwrap().read(*next, CHUNK_BYTES);
    *next = new_next;
    if dropped > 0 && !first_read {
        log::warn!("{reader} is too slow, {dropped} log lines dropped");
    }
    text
}

/// True if the connection has room for a chunk, so that sending it will not wait.
fn can_send(socket: c_int) -> bool {
    let mut poll = sys::pollfd {
        fd: socket,
        events: sys::POLLOUT as _,
        revents: 0,
    };
    unsafe { sys::poll(&mut poll, 1, 0) > 0 && poll.revents & sys::POLLOUT as i16 != 0 }
}
