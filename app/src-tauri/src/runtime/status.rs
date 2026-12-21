use cheevo_core::presence::{Presence, badge_url, image_url};
use cheevo_core::ra::RaError;
use cheevo_core::roles::Role;
use cheevo_core::state::LastGame;
use serde::Serialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Status {
    #[default]
    Stopped,
    MissingCredentials,
    Starting,
    Shown,
    NotPlaying,
    NotActive,
    DiscordNotOpen,
    DiscordRefused,
    RaFailed {
        error: RaError,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Light {
    Off,
    Starting,
    On,
    Error,
}

impl Status {
    pub fn is_running(self) -> bool {
        !matches!(self, Self::Stopped | Self::MissingCredentials)
    }

    pub fn light(self) -> Light {
        match self {
            Self::Stopped | Self::NotPlaying | Self::NotActive => Light::Off,
            Self::Starting => Light::Starting,
            Self::Shown => Light::On,
            Self::MissingCredentials
            | Self::DiscordNotOpen
            | Self::DiscordRefused
            | Self::RaFailed { .. } => Light::Error,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Snapshot {
    pub status: Status,
    pub wait_seconds: Option<u32>,
    pub presence: Option<Presence>,
    pub rich_presence: Option<String>,
    pub last_game: Option<LastGame>,
    pub game_image: Option<String>,
    pub badges: Vec<Option<String>>,
    pub role: Option<Role>,
    pub dev_mode: bool,
}

impl Snapshot {
    pub fn set_last_game(&mut self, last_game: Option<&LastGame>) {
        self.last_game = last_game.cloned();
        self.game_image = last_game
            .and_then(|game| game.image_icon.as_deref())
            .map(image_url);
        self.badges = last_game
            .map(|game| game.achievements.as_slice())
            .unwrap_or_default()
            .iter()
            .map(|achievement| achievement.badge.as_deref().map(badge_url))
            .collect();
    }

    pub fn headline(&self) -> String {
        match (self.status, &self.presence) {
            (Status::Shown, Some(presence)) if presence.developing => {
                format!("Developing {}", presence.game_title)
            }
            (Status::Shown, Some(presence)) => format!("Playing {}", presence.game_title),
            (Status::Shown, None) => "Shown on Discord".to_owned(),
            (Status::Stopped, _) => "Stopped".to_owned(),
            (Status::MissingCredentials, _) => "Username or API Key missing".to_owned(),
            (Status::Starting, _) => "Starting…".to_owned(),
            (Status::NotPlaying, _) => "Not playing".to_owned(),
            (Status::NotActive, _) => "Not actively playing".to_owned(),
            (Status::DiscordNotOpen, _) => "Discord is not open".to_owned(),
            (Status::DiscordRefused, _) => "Discord connection failed".to_owned(),
            (Status::RaFailed { error }, _) => error.to_string(),
        }
    }
}
