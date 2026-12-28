use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

static DOLPHIN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\d\d:\d\d:\d{3} \S+:\d+ [A-Z]\[(?:Achievements|RetroAchievements)\]: (.*)$")
        .expect("valid pattern")
});

static RETROARCH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:\[[A-Z]+\] )?\[RCHEEVOS\]:? (.*)$").expect("valid pattern"));

static RALIBRETRO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\d{6}\.\d{3}\|[A-Z ]{4}\| (.*)$").expect("valid pattern"));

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

static ATTEMPT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^Leaderboard (\d+) (started|canceled): (.*)$").expect("valid pattern")
});

static SUBMITTED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^Submitting (.*?) \((-?\d+)\) for leaderboard (\d+): (.*)$")
        .expect("valid pattern")
});

static NOT_SENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:Leaderboard (\d+) entry submission (?:not allowed in .*|blocked by client)|Spectated .*? \(-?\d+\) for leaderboard (\d+): .*)$",
    )
    .expect("valid pattern")
});

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Emulator {
    RetroArch,
    Dolphin,
    RALibretro,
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
    LeaderboardStarted {
        id: u32,
        title: String,
    },
    LeaderboardFailed {
        id: u32,
        title: String,
    },
    LeaderboardSubmitted {
        id: u32,
        title: String,
        score: String,
        value: i64,
    },
    LeaderboardNotSent {
        id: u32,
    },
}

impl Event {
    pub fn parse(emulator: Emulator, line: &str) -> Option<Self> {
        let prefix = match emulator {
            Emulator::RetroArch => &RETROARCH,
            Emulator::Dolphin => &DOLPHIN,
            Emulator::RALibretro => &RALIBRETRO,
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
        if message.starts_with("Unloading game ") || message.starts_with("Log started at ") {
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
        if let Some(found) = ATTEMPT.captures(message) {
            let id = found[1].parse().ok()?;
            let title = found[3].to_owned();
            return Some(if &found[2] == "started" {
                Self::LeaderboardStarted { id, title }
            } else {
                Self::LeaderboardFailed { id, title }
            });
        }
        if let Some(found) = SUBMITTED.captures(message) {
            return Some(Self::LeaderboardSubmitted {
                id: found[3].parse().ok()?,
                title: found[4].to_owned(),
                score: found[1].trim().to_owned(),
                value: found[2].parse().ok()?,
            });
        }
        if let Some(found) = NOT_SENT.captures(message) {
            let id = found.get(1).or(found.get(2))?.as_str().parse().ok()?;
            return Some(Self::LeaderboardNotSent { id });
        }
        let found = LOADED.captures(message)?;
        Some(Self::GameLoaded {
            id: found[1].parse().ok()?,
            hardcore: &found[2] == "enabled",
            spectating: found.get(3).is_some(),
        })
    }
}
