//! Plain logic without ESP32 libraries, so it can be tested on the Mac. One module per job.

pub mod ds18b20;
pub mod echo;
pub mod log_buffer;
pub mod nmea;
pub mod power;
pub mod reading;
pub mod tuss;
