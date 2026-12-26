//! Recent log lines in memory, for `/logs`.

use std::collections::VecDeque;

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
