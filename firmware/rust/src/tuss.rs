//! SPI frames of the TUSS4470 sonar chip: 16 bits, highest first.
//!
//! To the chip: bit 15 read, 14-9 register, 8 parity, 7-0 value.
//! Back, in the same frame: bit 15 last frame was damaged, 14-9 state, 8 parity, 7-0 value.
//! With the parity bit, a frame always has an odd number of ones.

const READ: u16 = 1 << 15;
const PARITY: u16 = 1 << 8;

const DAMAGED: u16 = 1 << 15;
const VOLTAGE_READY: u16 = 1 << 14;
/// Wrong pulse count, stuck burst input, damaged factory settings.
const FAULTS: u16 = 0b111 << 11;

pub fn write(register: u8, value: u8) -> [u8; 2] {
    frame(u16::from(register) << 9 | u16::from(value))
}

pub fn read(register: u8) -> [u8; 2] {
    frame(READ | u16::from(register) << 9)
}

fn frame(bits: u16) -> [u8; 2] {
    let parity = if is_odd(bits) { 0 } else { PARITY };
    (bits | parity).to_be_bytes()
}

fn is_odd(bits: u16) -> bool {
    bits.count_ones() % 2 == 1
}

/// Checks that the chip answered a read with `expected`.
pub fn check_value(answer: [u8; 2], expected: u8) -> Result<(), String> {
    let bits = u16::from_be_bytes(answer);
    // A stuck line gives all zeros or all ones, both with a wrong parity.
    if !is_odd(bits) || bits & DAMAGED != 0 {
        return Err("no valid answer from the sonar chip".into());
    }
    if answer[1] != expected {
        return Err(format!(
            "sonar chip has {:#04x} instead of {expected:#04x}",
            answer[1]
        ));
    }
    Ok(())
}

/// Also checks that the chip reports no fault.
pub fn check_working(answer: [u8; 2], expected: u8) -> Result<(), String> {
    check_value(answer, expected)?;
    let bits = u16::from_be_bytes(answer);
    if bits & FAULTS != 0 {
        return Err(format!("sonar chip reports a fault: {bits:#06x}"));
    }
    Ok(())
}

/// The burst had its full voltage. Without it the echo is weaker, but still valid.
pub fn voltage_ready(answer: [u8; 2]) -> bool {
    u16::from_be_bytes(answer) & VOLTAGE_READY != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_have_odd_parity() {
        // 0x16 << 9 = 0x2C00 (3 ones) and 0x0E (3 ones): 6 ones, so the parity bit is set.
        assert_eq!(write(0x16, 0x0E), [0x2D, 0x0E]);
        // 0x8000 | 0x2C00: 4 ones.
        assert_eq!(read(0x16), [0xAD, 0x00]);
        // 0x10 << 9 = 0x2000 (1 one) and 0x1D (4 ones): already odd.
        assert_eq!(write(0x10, 0x1D), [0x20, 0x1D]);
    }

    #[test]
    fn good_answer() {
        assert_eq!(check_working(frame(VOLTAGE_READY | 0x0E), 0x0E), Ok(()));
    }

    #[test]
    fn missing_or_confused_chip() {
        for answer in [[0, 0], [0xFF, 0xFF], frame(DAMAGED | 0x0E)] {
            assert!(check_value(answer, 0x0E).is_err());
        }
        let [high, low] = frame(VOLTAGE_READY | 0x0E);
        assert!(check_value([high ^ 1, low], 0x0E).is_err());
    }

    #[test]
    fn lost_settings() {
        assert!(check_value(frame(VOLTAGE_READY | 0x20), 0x0E).is_err());
    }

    #[test]
    fn faults() {
        for fault in [1 << 11, 1 << 12, 1 << 13] {
            assert!(check_working(frame(VOLTAGE_READY | fault | 0x0E), 0x0E).is_err());
        }
    }

    #[test]
    fn low_voltage_is_not_an_error() {
        assert_eq!(check_working(frame(0x0E), 0x0E), Ok(()));
        assert!(!voltage_ready(frame(0x0E)));
        assert!(voltage_ready(frame(VOLTAGE_READY | 0x0E)));
    }
}
