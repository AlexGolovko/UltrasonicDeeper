//! Position from the text lines of the GPS.

/// Degrees; south and west are negative.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Position {
    pub latitude: f64,
    pub longitude: f64,
}

/// What a GGA line says. Other lines and damaged ones give `None`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gga {
    NoFix,
    Fix(Position),
}

/// `$GNGGA,time,latitude,N,longitude,E,quality,...*checksum`
pub fn parse_gga(line: &str) -> Option<Gga> {
    let (body, checksum) = line.trim().strip_prefix('$')?.split_once('*')?;
    if u8::from_str_radix(checksum, 16).ok()? != body.bytes().fold(0, |sum, b| sum ^ b) {
        return None;
    }
    let fields: Vec<&str> = body.split(',').collect();
    // The first two letters are the satellite system: GP, GN, ...
    if fields.len() < 7 || !fields[0].ends_with("GGA") {
        return None;
    }
    // 6 is a guess without satellites, 7 is typed in by hand, 8 is a simulator.
    if matches!(fields[6], "" | "0" | "6" | "7" | "8") {
        return Some(Gga::NoFix);
    }
    Some(Gga::Fix(Position {
        latitude: degrees(fields[2], fields[3], "S")?,
        longitude: degrees(fields[4], fields[5], "W")?,
    }))
}

/// `5027.0074` is 50 degrees and 27.0074 minutes.
fn degrees(value: &str, side: &str, negative: &str) -> Option<f64> {
    let value: f64 = value.parse().ok()?;
    let whole = (value / 100.0).trunc();
    let degrees = whole + (value - whole * 100.0) / 60.0;
    Some(if side == negative { -degrees } else { degrees })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(body: &str) -> String {
        let sum = body.bytes().fold(0, |sum, b| sum ^ b);
        format!("${body}*{sum:02X}\r\n")
    }

    #[test]
    fn known_line() {
        let gga = "$GPGGA,123519,4807.038,N,01131.000,E,1,08,0.9,545.4,M,46.9,M,,*47";
        let Some(Gga::Fix(position)) = parse_gga(gga) else {
            panic!("no fix")
        };
        assert!((position.latitude - 48.1173).abs() < 1e-6);
        assert!((position.longitude - 11.516667).abs() < 1e-6);
    }

    #[test]
    fn south_and_west_are_negative() {
        let gga = line("GNGGA,1,3330.0000,S,07030.0000,W,1,08,0.9,1,M,1,M,,");
        assert_eq!(
            parse_gga(&gga),
            Some(Gga::Fix(Position {
                latitude: -33.5,
                longitude: -70.5
            }))
        );
    }

    #[test]
    fn no_fix() {
        assert_eq!(
            parse_gga(&line("GNGGA,,,,,,0,00,25.5,,,,,,")),
            Some(Gga::NoFix)
        );
        assert_eq!(
            parse_gga(&line("GNGGA,1,3330.0000,S,07030.0000,W,6,00,25.5,,,,,,")),
            Some(Gga::NoFix)
        );
    }

    #[test]
    fn other_and_damaged_lines() {
        let rmc = line("GNRMC,1,A,3330.0000,S,07030.0000,W,0,0,1,,,A");
        for text in [&rmc, "", "$", "$GNGGA", "$GNGGA*zz", "$GPGGA,1,2*00"] {
            assert_eq!(parse_gga(text), None);
        }
    }
}
