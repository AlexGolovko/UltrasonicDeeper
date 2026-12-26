//! Finds the depth in the samples of one listening window, and packs them for the app.
//! The first sample is the start of the burst.

/// Time between two samples: 83,333 per second.
pub const SAMPLE_MICROS: u32 = 12;
/// One window: 67 ms, sound to 50 m and back.
pub const SAMPLES: usize = 5616;

/// The highest value of a sample (12 bits) is 4095.
const MIN_ABOVE_NOISE: u16 = 200; // assumption, tune in water
/// About 0.5 m, where the burst itself still rings.
const BLIND: usize = 56; // assumption, tune in water
const SPEED_OF_SOUND: f32 = 1482.7; // m/s in water
/// Samples per byte for the app. One byte is then about 2.7 cm.
const GROUP: usize = 3;

/// Depth in metres, `None` if nothing stands out from the noise.
pub fn find_depth(samples: &[u16]) -> Option<f32> {
    let heard = samples.get(BLIND..)?;
    let noise = heard.iter().map(|s| u32::from(*s)).sum::<u32>() / heard.len() as u32;
    let noise = noise as u16;
    // The burst may still ring here: listen only after it has faded.
    let faded = heard
        .iter()
        .position(|s| *s <= noise + MIN_ABOVE_NOISE / 2)?;
    // Of equally strong echoes the first one is the bottom, the later ones are its bounces.
    let (peak_at, peak) = heard
        .iter()
        .copied()
        .enumerate()
        .skip(faded)
        .rev()
        .max_by_key(|(_, s)| *s)?;
    if peak < noise + MIN_ABOVE_NOISE {
        return None;
    }
    // The echo starts where it rises above half.
    let half = noise + (peak - noise) / 2;
    let before = heard[..peak_at].iter().rposition(|s| *s <= half)?;
    let micros = (BLIND + before + 1) as f32 * SAMPLE_MICROS as f32;
    Some(SPEED_OF_SOUND * micros / 1e6 / 2.0)
}

/// Base64 of the strongest sample of each group, one byte each.
pub fn encode(samples: &[u16]) -> String {
    let bytes: Vec<u8> = samples
        .chunks(GROUP)
        .map(|group| (group.iter().max().unwrap_or(&0) >> 4) as u8)
        .collect();
    base64(&bytes)
}

fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let bits = (0..3).fold(0, |bits, i| {
            bits << 8 | u32::from(*chunk.get(i).unwrap_or(&0))
        });
        for i in 0..4 {
            text.push(if i <= chunk.len() {
                LETTERS[(bits >> (18 - 6 * i) & 63) as usize] as char
            } else {
                '='
            });
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Noise around 100, the burst ringing at the start.
    fn quiet_water() -> Vec<u16> {
        let mut samples: Vec<u16> = (0..SAMPLES).map(|i| 90 + (i % 20) as u16).collect();
        samples[..40].fill(4000);
        samples
    }

    #[test]
    fn finds_where_the_echo_starts() {
        let mut samples = quiet_water();
        // 10 m: 13.49 ms there and back, sample 1124.
        samples[1124..1160].fill(1500);
        samples[1130] = 1800;
        assert!((find_depth(&samples).unwrap() - 10.0).abs() < 0.01);
    }

    #[test]
    fn the_strongest_echo_wins() {
        let mut samples = quiet_water();
        samples[300..310].fill(600); // a fish
        samples[1124..1160].fill(1500);
        assert!((find_depth(&samples).unwrap() - 10.0).abs() < 0.01);
    }

    #[test]
    fn quiet_water_has_no_depth() {
        assert_eq!(find_depth(&quiet_water()), None);
        assert_eq!(find_depth(&[4095; SAMPLES]), None);
        assert_eq!(find_depth(&[]), None);
    }

    #[test]
    fn long_ringing_is_not_an_echo() {
        let mut samples = quiet_water();
        samples[..80].fill(4000);
        assert_eq!(find_depth(&samples), None);
        samples[1124..1160].fill(1500); // weaker than the ringing
        assert!((find_depth(&samples).unwrap() - 10.0).abs() < 0.01);
    }

    #[test]
    fn the_first_of_equal_echoes_wins() {
        let mut samples = quiet_water();
        samples[1124..1160].fill(4095);
        samples[2248..2290].fill(4095); // its second bounce
        assert!((find_depth(&samples).unwrap() - 10.0).abs() < 0.01);
    }

    #[test]
    fn base64_matches_the_standard() {
        // RFC 4648
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64(&[0xFB, 0xFF, 0xFE]), "+//+");
    }

    #[test]
    fn a_group_keeps_its_strongest_sample() {
        assert_eq!(
            encode(&[0, 4095, 16, 0, 0, 16, 0, 0, 0]),
            base64(&[255, 1, 0])
        );
        assert_eq!(encode(&[0; SAMPLES]).len(), 2496);
    }
}
