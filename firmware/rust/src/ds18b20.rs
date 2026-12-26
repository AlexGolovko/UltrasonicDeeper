//! Data of the DS18B20 water temperature sensor.

/// Temperature in °C from the 9 bytes a DS18B20 sends, or `None` if the checksum is wrong.
pub fn decode(data: &[u8; 9]) -> Option<f32> {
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

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(decode(&sensor_data(0x0191)), Some(25.1)); // 25.0625
        assert_eq!(decode(&sensor_data(0)), Some(0.0));
        assert_eq!(decode(&sensor_data(0xFFF8u16 as i16)), Some(-0.5));
        assert_eq!(decode(&sensor_data(0xFE6Fu16 as i16)), Some(-25.1));
        // -25.0625
    }

    #[test]
    fn bad_sensor_data_is_rejected() {
        let mut data = sensor_data(0x0191);
        data[0] ^= 1;
        assert_eq!(decode(&data), None);
        assert_eq!(decode(&[0; 9]), None);
        assert_eq!(decode(&[0xFF; 9]), None);
    }
}
