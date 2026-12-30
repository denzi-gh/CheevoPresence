use std::ops::Range;
use std::path::Path;
use std::time::Duration;

use super::{Emulator, Tail};

const FILE: &str = "vblank_times.txt";
const AT_60_HZ: Range<f64> = 15.2..18.3;
const AT_50_HZ: Range<f64> = 18.3..21.5;

#[derive(Debug)]
pub struct Frames {
    tail: Tail,
    at_60_hz: usize,
    at_50_hz: usize,
    are_counted: bool,
}

impl Frames {
    pub fn attach(emulator: Emulator, log: &Path) -> Option<Self> {
        if emulator != Emulator::Dolphin {
            return None;
        }
        let mut frames = Self {
            tail: Tail::new(log.with_file_name(FILE)),
            at_60_hz: 0,
            at_50_hz: 0,
            are_counted: false,
        };
        frames.count();
        Some(frames)
    }

    pub fn passed(&mut self) -> Option<Duration> {
        let frames = self.count();
        self.are_counted |= frames > 0;
        let rate = if self.at_50_hz > self.at_60_hz {
            50
        } else {
            60
        };
        self.are_counted
            .then(|| Duration::from_secs(1) * frames / rate)
    }

    fn count(&mut self) -> u32 {
        let lines = self.tail.read_lines().unwrap_or_default();
        for took in lines.iter().filter_map(|line| line.trim().parse().ok()) {
            self.at_60_hz += usize::from(AT_60_HZ.contains(&took));
            self.at_50_hz += usize::from(AT_50_HZ.contains(&took));
        }
        u32::try_from(lines.len()).unwrap_or(u32::MAX)
    }
}
