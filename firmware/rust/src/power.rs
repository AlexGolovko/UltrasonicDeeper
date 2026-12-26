//! When the float switches itself off.

use std::time::{Duration, Instant};

const MAX_IDLE: Duration = Duration::from_secs(10 * 60);
/// Volts. Below it the cells wear out.
const LOW_BATTERY: f32 = 3.2; // assumption
/// Low readings in a row, so that a short dip does not count.
const MAX_LOW: u32 = 3;

pub struct SwitchOff {
    last_client: Instant,
    low_readings: u32,
}

impl SwitchOff {
    pub fn new(now: Instant) -> Self {
        Self {
            last_client: now,
            low_readings: 0,
        }
    }

    pub fn client_seen(&mut self, now: Instant) {
        self.last_client = now;
    }

    pub fn battery_read(&mut self, volts: f32) {
        self.low_readings = if volts <= LOW_BATTERY {
            self.low_readings + 1
        } else {
            0
        };
    }

    /// The reason to switch off now, if there is one.
    pub fn reason(&self, now: Instant) -> Option<&'static str> {
        if self.low_readings >= MAX_LOW {
            Some("battery is empty")
        } else if now - self.last_client >= MAX_IDLE {
            Some("no client for 10 minutes")
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: Duration = Duration::from_secs(60);

    #[test]
    fn off_after_ten_minutes_without_a_client() {
        let start = Instant::now();
        let mut rules = SwitchOff::new(start);
        assert_eq!(rules.reason(start + 9 * MINUTE), None);
        assert!(rules.reason(start + 10 * MINUTE).is_some());
        rules.client_seen(start + 9 * MINUTE);
        assert_eq!(rules.reason(start + 18 * MINUTE), None);
        assert!(rules.reason(start + 19 * MINUTE).is_some());
    }

    #[test]
    fn off_after_three_low_readings_in_a_row() {
        let now = Instant::now();
        let mut rules = SwitchOff::new(now);
        for volts in [3.1, 3.2, 3.3, 3.2, 3.1] {
            rules.battery_read(volts);
            assert_eq!(rules.reason(now), None);
        }
        rules.battery_read(3.0);
        assert!(rules.reason(now).is_some());
    }
}
