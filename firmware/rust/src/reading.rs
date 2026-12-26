//! The message for the app.

use crate::nmea::Position;

/// What the sonar found. The app gets it as `status`, with the meaning of the HTTP codes.
#[derive(Clone, Debug, PartialEq)]
pub enum Sonar {
    /// 200, or 404 when `depth` (metres) is `None`: it works, but nothing answered.
    Works { depth: Option<f32>, echo: String },
    /// 500
    Broken,
}

/// One frame. The app expects every value as a string.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    pub sonar: Sonar,
    /// Volts.
    pub battery: f32,
    /// °C, `None` when the sensor is missing.
    pub temperature: Option<f32>,
    /// `None` when the GPS has no fix.
    pub position: Option<Position>,
}

impl Reading {
    pub fn to_json(&self) -> String {
        let mut json = self.summary();
        if let Sonar::Works { echo, .. } = &self.sonar {
            json.pop(); // the closing bracket
            json += &format!(r#", "echo": "{echo}"}}"#);
        }
        json
    }

    /// The message without the long echo, for the log.
    pub fn summary(&self) -> String {
        let (status, depth) = match self.sonar {
            Sonar::Works { depth: Some(d), .. } => (200, format!("{d:.2}")),
            Sonar::Works { depth: None, .. } => (404, "-1".into()),
            Sonar::Broken => (500, "-1".into()),
        };
        let position = self.position.map_or(String::new(), |p| {
            format!(
                r#", "latitude": "{:.6}", "longitude": "{:.6}""#,
                p.latitude, p.longitude
            )
        });
        format!(
            r#"{{"status": "{status}", "depth": "{depth}", "battery": "{:.2}", "temperature": "{}"{position}}}"#,
            self.battery,
            self.temperature.unwrap_or(-273.0),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reading(sonar: Sonar) -> Reading {
        Reading {
            sonar,
            battery: 3.951,
            temperature: Some(14.5),
            position: None,
        }
    }

    #[test]
    fn valid_depth_with_position() {
        let mut reading = reading(Sonar::Works {
            depth: Some(3.418),
            echo: "AAEC".into(),
        });
        reading.position = Some(Position {
            latitude: 50.4501234,
            longitude: -30.5,
        });
        assert_eq!(
            reading.to_json(),
            r#"{"status": "200", "depth": "3.42", "battery": "3.95", "temperature": "14.5", "latitude": "50.450123", "longitude": "-30.500000", "echo": "AAEC"}"#
        );
    }

    #[test]
    fn no_echo() {
        let echo = "AAEC".into();
        assert_eq!(
            reading(Sonar::Works { depth: None, echo }).to_json(),
            r#"{"status": "404", "depth": "-1", "battery": "3.95", "temperature": "14.5", "echo": "AAEC"}"#
        );
    }

    #[test]
    fn everything_missing() {
        let mut reading = reading(Sonar::Broken);
        reading.temperature = None;
        assert_eq!(
            reading.to_json(),
            r#"{"status": "500", "depth": "-1", "battery": "3.95", "temperature": "-273"}"#
        );
    }
}
