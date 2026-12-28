use serde::{Deserialize, Serialize, Serializer};
use serde_json::Value;

use crate::popup::Popup;

pub const SCHEMA_VERSION: u32 = 3;
pub const MIN_INTERVAL_SECONDS: u32 = 45;
pub const MAX_INTERVAL_SECONDS: u32 = 120;
pub const DEFAULT_POPUP_VOLUME: u8 = 70;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Value")]
pub struct Config {
    pub username: String,
    pub show_profile_button: bool,
    pub show_gamepage_button: bool,
    pub show_achievement_progress: bool,
    pub show_total_playtime: bool,
    pub show_console_name_in_title: bool,
    pub strip_game_type_from_title: bool,
    pub use_retroachievements_developer_titles: bool,
    pub show_developer_sets_button: bool,
    pub interval: u32,
    pub clear_after: ClearAfter,
    pub start_on_boot: bool,
    pub show_popups: bool,
    pub show_popup_unlocked: bool,
    pub show_popup_progress: bool,
    pub show_popup_challenge: bool,
    pub show_popup_challenge_failed: bool,
    pub show_popup_leaderboard_started: bool,
    pub show_popup_leaderboard_failed: bool,
    pub show_popup_leaderboard_submitted: bool,
    pub show_popup_tracker: bool,
    pub popup_sound: PopupSound,
    pub popup_volume: u8,
    pub popup_corner: Corner,
    pub theme: Theme,
    pub log_level: LogLevel,
    pub schema_version: u32,
}

impl Config {
    pub fn shows(&self, popup: &Popup) -> bool {
        match popup {
            Popup::Unlocked(_) => self.show_popup_unlocked,
            Popup::Progress { .. } => self.show_popup_progress,
            Popup::Challenge { .. } => self.show_popup_challenge,
            Popup::ChallengeFailed { .. } => self.show_popup_challenge_failed,
            Popup::LeaderboardStarted { .. } => self.show_popup_leaderboard_started,
            Popup::LeaderboardFailed { .. } => self.show_popup_leaderboard_failed,
            Popup::LeaderboardSubmitted { .. } => self.show_popup_leaderboard_submitted,
            Popup::Tracker { .. } => self.show_popup_tracker,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            username: String::new(),
            show_profile_button: true,
            show_gamepage_button: true,
            show_achievement_progress: true,
            show_total_playtime: true,
            show_console_name_in_title: false,
            strip_game_type_from_title: true,
            use_retroachievements_developer_titles: true,
            show_developer_sets_button: true,
            interval: MIN_INTERVAL_SECONDS,
            clear_after: ClearAfter::default(),
            start_on_boot: false,
            show_popups: false,
            show_popup_unlocked: true,
            show_popup_progress: false,
            show_popup_challenge: false,
            show_popup_challenge_failed: false,
            show_popup_leaderboard_started: true,
            show_popup_leaderboard_failed: true,
            show_popup_leaderboard_submitted: true,
            show_popup_tracker: false,
            popup_sound: PopupSound::default(),
            popup_volume: DEFAULT_POPUP_VOLUME,
            popup_corner: Corner::default(),
            theme: Theme::default(),
            log_level: LogLevel::default(),
            schema_version: SCHEMA_VERSION,
        }
    }
}

impl From<&Value> for Config {
    fn from(raw: &Value) -> Self {
        let defaults = Self::default();
        let flag = |key: &str, default: bool| to_bool(&raw[key]).unwrap_or(default);
        Self {
            username: raw["username"].as_str().unwrap_or("").trim().to_owned(),
            show_profile_button: flag("show_profile_button", defaults.show_profile_button),
            show_gamepage_button: flag("show_gamepage_button", defaults.show_gamepage_button),
            show_achievement_progress: flag(
                "show_achievement_progress",
                defaults.show_achievement_progress,
            ),
            show_total_playtime: flag("show_total_playtime", defaults.show_total_playtime),
            show_console_name_in_title: flag(
                "show_console_name_in_title",
                defaults.show_console_name_in_title,
            ),
            strip_game_type_from_title: flag(
                "strip_game_type_from_title",
                defaults.strip_game_type_from_title,
            ),
            use_retroachievements_developer_titles: flag(
                "use_retroachievements_developer_titles",
                defaults.use_retroachievements_developer_titles,
            ),
            show_developer_sets_button: flag(
                "show_developer_sets_button",
                defaults.show_developer_sets_button,
            ),
            interval: to_interval(&raw["interval"]),
            clear_after: ClearAfter::parse(&raw["clear_after"]).unwrap_or_default(),
            start_on_boot: flag("start_on_boot", defaults.start_on_boot),
            show_popups: flag("show_popups", defaults.show_popups),
            show_popup_unlocked: flag("show_popup_unlocked", defaults.show_popup_unlocked),
            show_popup_progress: flag("show_popup_progress", defaults.show_popup_progress),
            show_popup_challenge: flag("show_popup_challenge", defaults.show_popup_challenge),
            show_popup_challenge_failed: flag(
                "show_popup_challenge_failed",
                defaults.show_popup_challenge_failed,
            ),
            show_popup_leaderboard_started: flag(
                "show_popup_leaderboard_started",
                defaults.show_popup_leaderboard_started,
            ),
            show_popup_leaderboard_failed: flag(
                "show_popup_leaderboard_failed",
                defaults.show_popup_leaderboard_failed,
            ),
            show_popup_leaderboard_submitted: flag(
                "show_popup_leaderboard_submitted",
                defaults.show_popup_leaderboard_submitted,
            ),
            show_popup_tracker: flag("show_popup_tracker", defaults.show_popup_tracker),
            popup_sound: parse_or_default(&raw["popup_sound"]),
            popup_volume: to_volume(&raw["popup_volume"]),
            popup_corner: parse_or_default(&raw["popup_corner"]),
            theme: parse_or_default(&raw["theme"]),
            log_level: parse_or_default(&raw["log_level"]),
            schema_version: SCHEMA_VERSION,
        }
    }
}

impl From<Value> for Config {
    fn from(raw: Value) -> Self {
        Self::from(&raw)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ClearAfter {
    #[default]
    Minutes3,
    Minutes5,
    Minutes10,
    Minutes30,
    Minutes60,
    Never,
}

impl ClearAfter {
    const TIMED: [Self; 5] = [
        Self::Minutes3,
        Self::Minutes5,
        Self::Minutes10,
        Self::Minutes30,
        Self::Minutes60,
    ];

    pub fn minutes(self) -> Option<u32> {
        match self {
            Self::Minutes3 => Some(3),
            Self::Minutes5 => Some(5),
            Self::Minutes10 => Some(10),
            Self::Minutes30 => Some(30),
            Self::Minutes60 => Some(60),
            Self::Never => None,
        }
    }

    pub fn from_timeout_seconds(seconds: i64) -> Self {
        if seconds <= 0 {
            return Self::Never;
        }
        Self::TIMED
            .into_iter()
            .find(|option| {
                option
                    .minutes()
                    .is_some_and(|minutes| i64::from(minutes) * 60 >= seconds)
            })
            .unwrap_or(Self::Minutes60)
    }

    fn parse(raw: &Value) -> Option<Self> {
        if raw.as_str().is_some_and(|text| text.trim() == "never") {
            return Some(Self::Never);
        }
        let minutes = to_int(raw)?;
        Self::TIMED
            .into_iter()
            .find(|option| option.minutes().map(i64::from) == Some(minutes))
    }
}

impl Serialize for ClearAfter {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.minutes() {
            Some(minutes) => serializer.serialize_u32(minutes),
            None => serializer.serialize_str("never"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    #[default]
    BottomRight,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PopupSound {
    Ps5,
    Xbox,
    #[default]
    Steam,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    System,
    #[default]
    Graphite,
    Paper,
    Moss,
    Coal,
    Ra,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Error,
    Warning,
    #[default]
    Info,
    Debug,
}

impl From<LogLevel> for tracing::Level {
    fn from(level: LogLevel) -> Self {
        match level {
            LogLevel::Error => Self::ERROR,
            LogLevel::Warning => Self::WARN,
            LogLevel::Info => Self::INFO,
            LogLevel::Debug => Self::DEBUG,
        }
    }
}

pub(crate) fn to_int(raw: &Value) -> Option<i64> {
    match raw {
        Value::Number(number) => number
            .as_i64()
            .or_else(|| number.as_f64().map(|value| value as i64)),
        Value::String(text) => text.trim().parse().ok(),
        _ => None,
    }
}

fn to_bool(raw: &Value) -> Option<bool> {
    match raw {
        Value::Bool(value) => Some(*value),
        Value::String(text) => match text.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => Some(true),
            "0" | "false" | "no" | "off" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

fn to_interval(raw: &Value) -> u32 {
    let minimum = i64::from(MIN_INTERVAL_SECONDS);
    let maximum = i64::from(MAX_INTERVAL_SECONDS);
    let interval = to_int(raw).unwrap_or(minimum).clamp(minimum, maximum);
    u32::try_from(interval).unwrap_or(MIN_INTERVAL_SECONDS)
}

fn to_volume(raw: &Value) -> u8 {
    to_int(raw).map_or(DEFAULT_POPUP_VOLUME, |volume| {
        u8::try_from(volume.clamp(0, 100)).unwrap_or(DEFAULT_POPUP_VOLUME)
    })
}

fn parse_or_default<T: for<'de> Deserialize<'de> + Default>(raw: &Value) -> T {
    T::deserialize(raw).unwrap_or_default()
}
