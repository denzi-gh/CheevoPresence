use std::sync::LazyLock;

use regex::Regex;
use serde::Serialize;

use crate::achievements::{PlayMode, Progress};
use crate::config::Config;
use crate::consoles;
use crate::ra::{GameMetadata, quote};

const MAX_TEXT_UNITS: usize = 128;
const MAX_BUTTON_LABEL_UNITS: usize = 32;
const SITE_URL: &str = "https://retroachievements.org";
const MEDIA_URL: &str = "https://media.retroachievements.org";

static GAME_TYPES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:~[^~\r\n]+~\s*)+").expect("valid pattern"));

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Activity {
    pub name: String,
    pub details: Option<String>,
    pub state: String,
    pub started_at: Option<i64>,
    pub large_image: Option<String>,
    pub large_text: String,
    pub small_image: Option<String>,
    pub small_text: String,
    pub party: Option<Party>,
    pub buttons: Vec<Button>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Party {
    pub id: String,
    pub size: u32,
    pub max: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Button {
    pub label: String,
    pub url: String,
}

#[derive(Clone, Copy, Debug)]
pub struct Session<'a> {
    pub username: &'a str,
    pub game_id: u32,
    pub game: &'a GameMetadata,
    pub rich_presence: &'a str,
    pub progress: Progress,
    pub mode: Option<PlayMode>,
    pub started_at: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Presence {
    pub activity: Activity,
    pub game_title: String,
    pub earned: u32,
    pub developing: bool,
}

impl Presence {
    pub fn build(config: &Config, session: &Session) -> Self {
        let game = session.game;
        let game_title = if config.strip_game_type_from_title {
            strip_game_types(&game.title)
        } else {
            &game.title
        };
        let shown_title = if config.show_console_name_in_title {
            format!("{game_title} ({})", game.console_name)
        } else {
            game_title.to_owned()
        };
        let developer_title = developer_title(session.rich_presence);
        let (name, details) = match developer_title {
            Some(title) if config.use_retroachievements_developer_titles => {
                (title.to_owned(), shown_title)
            }
            Some(_) => (
                format!("🛠️ {shown_title} 🛠️"),
                session.rich_presence.to_owned(),
            ),
            None => (shown_title, session.rich_presence.to_owned()),
        };
        let (state, earned) = achievement_state(session.progress, session.mode);
        let total = session.progress.total;
        let counted = config.show_achievement_progress && total > 0;
        // Without a mode the state already is the counter, Discord would show it twice.
        let state_is_counter = session.mode.is_none() && session.progress.earned > 0;

        Self {
            activity: Activity {
                name: shorten(&name, MAX_TEXT_UNITS),
                details: (!details.is_empty()).then(|| shorten(&details, MAX_TEXT_UNITS)),
                state,
                started_at: session.started_at,
                large_image: game.image_icon.as_deref().map(image_url),
                large_text: if counted {
                    format!("{earned}/{total} achievements")
                } else {
                    shorten(game_title, MAX_TEXT_UNITS)
                },
                small_image: consoles::icon_url(game.console_id).map(str::to_owned),
                small_text: game.console_name.clone(),
                party: (counted && !state_is_counter).then(|| Party {
                    id: format!("ra_{}", session.game_id),
                    size: earned,
                    max: total,
                }),
                buttons: buttons(config, session, developer_title.is_some()),
            },
            game_title: game_title.to_owned(),
            earned,
            developing: developer_title.is_some(),
        }
    }
}

pub fn image_url(icon: &str) -> String {
    format!("{MEDIA_URL}{icon}")
}

pub fn badge_url(name: &str) -> String {
    format!("{MEDIA_URL}/Badge/{name}")
}

pub fn profile_url(username: &str) -> String {
    format!("{SITE_URL}/user/{}", quote(username))
}

fn strip_game_types(title: &str) -> &str {
    let stripped = GAME_TYPES
        .find(title)
        .map_or(title, |types| &title[types.end()..])
        .trim_start();
    if stripped.is_empty() { title } else { stripped }
}

fn developer_title(rich_presence: &str) -> Option<&'static str> {
    match rich_presence.trim().to_lowercase().as_str() {
        "developing achievements" => Some("Developing RetroAchievements"),
        "fixing achievements" => Some("Fixing RetroAchievements"),
        "inspecting memory" => Some("Inspecting Memory for RetroAchievements"),
        _ => None,
    }
}

fn achievement_state(progress: Progress, mode: Option<PlayMode>) -> (String, u32) {
    let Progress {
        total,
        earned,
        earned_hardcore,
    } = progress;
    if total == 0 {
        return ("No achievements available".to_owned(), 0);
    }
    if earned == 0 {
        return ("No achievements yet".to_owned(), 0);
    }
    match mode {
        Some(PlayMode::Hardcore) => ("🏆 Hardcore".to_owned(), earned_hardcore),
        Some(PlayMode::Softcore) => ("🏆 Softcore".to_owned(), earned),
        None => (format!("🏆 {earned}/{total}"), earned),
    }
}

fn buttons(config: &Config, session: &Session, developing: bool) -> Vec<Button> {
    let username = session.username;
    let profile_url = profile_url(username);
    let mut buttons = Vec::new();
    if config.show_gamepage_button {
        buttons.push(Button {
            label: "View on RetroAchievements".to_owned(),
            url: format!("{SITE_URL}/game/{}", session.game_id),
        });
    }
    if config.show_profile_button {
        buttons.push(if developing && config.show_developer_sets_button {
            Button {
                label: created_sets_label(username),
                url: format!("{profile_url}/developer/sets"),
            }
        } else {
            Button {
                label: shorten(&format!("{username}'s RA Page"), MAX_BUTTON_LABEL_UNITS),
                url: profile_url,
            }
        });
    }
    buttons
}

fn created_sets_label(username: &str) -> String {
    let label = format!("View {username}'s Created Sets");
    if utf16_len(&label) <= MAX_BUTTON_LABEL_UNITS {
        label
    } else {
        shorten(&format!("{username}'s Sets"), MAX_BUTTON_LABEL_UNITS)
    }
}

fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

fn shorten(text: &str, max_units: usize) -> String {
    if utf16_len(text) <= max_units {
        return text.to_owned();
    }
    let mut units = 0;
    let kept: String = text
        .chars()
        .take_while(|character| {
            units += character.len_utf16();
            units <= max_units - 3
        })
        .collect();
    kept + "..."
}
