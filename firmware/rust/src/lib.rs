//! Plain logic without ESP32 libraries, so it can be tested on the Mac.

use std::collections::VecDeque;

/// One frame for the app. The app expects every value as a string.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    pub status: u16,
    pub depth: f32,
    pub battery: f32,
    /// `None` when the sensor is missing.
    pub temperature: Option<f32>,
}

impl Reading {
    /// "No echo": what the float sends until it can measure depth and battery.
    pub fn no_depth(temperature: Option<f32>) -> Self {
        Self {
            status: 300,
            depth: -1.0,
            battery: 0.0,
            temperature,
        }
    }

    pub fn to_json(&self) -> String {
        format!(
            r#"{{"status": "{}", "depth": "{}", "battery": "{}", "temperature": "{}"}}"#,
            self.status,
            self.depth,
            self.battery,
            self.temperature.unwrap_or(-273.0)
        )
    }
}

/// Temperature in °C from the 9 bytes a DS18B20 sends, or `None` if the checksum is wrong.
pub fn decode_ds18b20(data: &[u8; 9]) -> Option<f32> {
    // All zeros (data line stuck low) has a correct checksum, but is not a reading.
    if data.iter().all(|b| *b == 0) || crc8(&data[..8]) != data[8] {
        return None;
    }
    let raw = i16::from_le_bytes([data[0], data[1]]);
    // One decimal: the sensor is only accurate to 0.5 °C.
    Some((f32::from(raw) / 16.0 * 10.0).round() / 10.0)
}

/// Checksum used by 1-Wire sensors.
fn crc8(data: &[u8]) -> u8 {
    data.iter().fold(0, |crc, byte| {
        (0..8).fold(crc ^ byte, |c, _| {
            if c & 1 == 1 {
                (c >> 1) ^ 0x8C
            } else {
                c >> 1
            }
        })
    })
}

/// The most recent log lines, up to `capacity` bytes. The oldest are dropped first.
pub struct LogBuffer {
    lines: VecDeque<String>,
    bytes: usize,
    capacity: usize,
    first: u64,
}

impl LogBuffer {
    pub const fn new(capacity: usize) -> Self {
        Self {
            lines: VecDeque::new(),
            bytes: 0,
            capacity,
            first: 0,
        }
    }

    pub fn push(&mut self, line: String) {
        self.bytes += line.len();
        self.lines.push_back(line);
        while self.bytes > self.capacity {
            let Some(old) = self.lines.pop_front() else {
                break;
            };
            self.bytes -= old.len();
            self.first += 1;
        }
    }

    /// Joins lines from number `next` on into one text of about `max` bytes (at least one line).
    /// Returns the text, the next line number, and how many lines were already dropped.
    pub fn read(&self, next: u64, max: usize) -> (String, u64, u64) {
        let start = next.max(self.first);
        let mut text = String::new();
        let mut end = start;
        for line in self.lines.iter().skip((start - self.first) as usize) {
            if !text.is_empty() && text.len() + line.len() > max {
                break;
            }
            text.push_str(line);
            end += 1;
        }
        (text, end, start - next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_without_sensor() {
        assert_eq!(
            Reading::no_depth(None).to_json(),
            r#"{"status": "300", "depth": "-1", "battery": "0", "temperature": "-273"}"#
        );
    }

    #[test]
    fn json_with_values() {
        let reading = Reading {
            status: 200,
            depth: 3.42,
            battery: 3.95,
            temperature: Some(14.5),
        };
        assert_eq!(
            reading.to_json(),
            r#"{"status": "200", "depth": "3.42", "battery": "3.95", "temperature": "14.5"}"#
        );
    }

    fn sensor_data(raw: i16) -> [u8; 9] {
        let [low, high] = raw.to_le_bytes();
        let mut data = [low, high, 0x4B, 0x46, 0x7F, 0xFF, 0x0C, 0x10, 0];
        data[8] = crc8(&data[..8]);
        data
    }

    #[test]
    fn checksum_matches_the_maxim_example() {
        // Application note 27: address 02 1C B8 01 00 00 00 has checksum A2.
        assert_eq!(crc8(&[0x02, 0x1C, 0xB8, 0x01, 0, 0, 0]), 0xA2);
    }

    #[test]
    fn temperatures_from_the_datasheet() {
        assert_eq!(decode_ds18b20(&sensor_data(0x0191)), Some(25.1)); // 25.0625
        assert_eq!(decode_ds18b20(&sensor_data(0)), Some(0.0));
        assert_eq!(decode_ds18b20(&sensor_data(0xFFF8u16 as i16)), Some(-0.5));
        assert_eq!(decode_ds18b20(&sensor_data(0xFE6Fu16 as i16)), Some(-25.1));
        // -25.0625
    }

    #[test]
    fn bad_sensor_data_is_rejected() {
        let mut data = sensor_data(0x0191);
        data[0] ^= 1;
        assert_eq!(decode_ds18b20(&data), None);
        assert_eq!(decode_ds18b20(&[0; 9]), None);
        assert_eq!(decode_ds18b20(&[0xFF; 9]), None);
    }

    fn buffer(capacity: usize, lines: &[&str]) -> LogBuffer {
        let mut buffer = LogBuffer::new(capacity);
        for line in lines {
            buffer.push(line.to_string());
        }
        buffer
    }

    #[test]
    fn log_buffer_keeps_everything_that_fits() {
        let buffer = buffer(6, &["a\n", "b\n", "c\n"]);
        assert_eq!(buffer.read(0, 100), ("a\nb\nc\n".into(), 3, 0));
        assert_eq!(buffer.read(3, 100), ("".into(), 3, 0));
    }

    #[test]
    fn log_buffer_drops_the_oldest_and_counts_them() {
        let buffer = buffer(6, &["a\n", "b\n", "c\n", "d\n", "e\n"]);
        assert_eq!(buffer.read(0, 100), ("c\nd\ne\n".into(), 5, 2));
        // A reader that is only a little behind lost less.
        assert_eq!(buffer.read(1, 100), ("c\nd\ne\n".into(), 5, 1));
        assert_eq!(buffer.read(4, 100), ("e\n".into(), 5, 0));
    }

    #[test]
    fn log_buffer_reads_in_parts() {
        let buffer = buffer(100, &["long line\n", "b\n", "c\n"]);
        assert_eq!(buffer.read(0, 5), ("long line\n".into(), 1, 0));
        assert_eq!(buffer.read(1, 5), ("b\nc\n".into(), 3, 0));
    }

    #[test]
    fn log_buffer_survives_a_line_that_is_too_long() {
        let buffer = buffer(3, &["a\n", "much too long\n"]);
        assert_eq!(buffer.read(0, 100), ("".into(), 2, 2));
    }
}
