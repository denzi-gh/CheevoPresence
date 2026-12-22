use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

static DOLPHIN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\d\d:\d\d:\d{3} \S+:\d+ [A-Z]\[(?:Achievements|RetroAchievements)\]: (.*)$")
        .expect("valid pattern")
});

static RETROARCH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:\[[A-Z]+\] )?\[RCHEEVOS\]:? (.*)$").expect("valid pattern"));

static LOADED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^Game (\d+) loaded, hardcore (enabled|disabled)(, spectating)?$")
        .expect("valid pattern")
});

static UNLOCKED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^Awarding achievement (\d+): (.*)$").expect("valid pattern"));

static SCORED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^Achievement (\d+) awarded(?: after \d+ attempts)?, new score: (\d+)$")
        .expect("valid pattern")
});

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Emulator {
    RetroArch,
    Dolphin,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    GameLoaded {
        id: u32,
        hardcore: bool,
        spectating: bool,
    },
    GameClosed,
    HardcoreChanged(bool),
    Reset,
    Unlocked {
        id: u32,
        title: String,
    },
    Scored {
        achievement: u32,
        total: u32,
    },
}

impl Event {
    pub fn parse(emulator: Emulator, line: &str) -> Option<Self> {
        let prefix = match emulator {
            Emulator::RetroArch => &RETROARCH,
            Emulator::Dolphin => &DOLPHIN,
        };
        Self::from_message(prefix.captures(line.trim_end())?.get(1)?.as_str())
    }

    fn from_message(message: &str) -> Option<Self> {
        match message {
            "Hardcore enabled" | "Hardcore enabled, waiting for reset" => {
                return Some(Self::HardcoreChanged(true));
            }
            "Hardcore disabled" => return Some(Self::HardcoreChanged(false)),
            "Resetting runtime" => return Some(Self::Reset),
            "Game closed." => return Some(Self::GameClosed),
            _ => {}
        }
        if message.starts_with("Unloading game ") {
            return Some(Self::GameClosed);
        }
        if let Some(found) = UNLOCKED.captures(message) {
            return Some(Self::Unlocked {
                id: found[1].parse().ok()?,
                title: found[2].to_owned(),
            });
        }
        if let Some(found) = SCORED.captures(message) {
            return Some(Self::Scored {
                achievement: found[1].parse().ok()?,
                total: found[2].parse().ok()?,
            });
        }
        let found = LOADED.captures(message)?;
        Some(Self::GameLoaded {
            id: found[1].parse().ok()?,
            hardcore: &found[2] == "enabled",
            spectating: found.get(3).is_some(),
        })
    }
}
