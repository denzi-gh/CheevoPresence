use cheevo_core::achievements::{Achievement, PlayMode, Progress};
use cheevo_core::config::Config;
use cheevo_core::log::Area;
use cheevo_core::log::tracing::Level;
use cheevo_core::log_event;
use cheevo_core::presence::{Activity, Presence, Session};
use cheevo_core::ra::{Credentials, GameMetadata, RaError, latest_mode};
use cheevo_core::state::LastGame;
use time::OffsetDateTime;

use super::api::RaApi;

const RECENT_GAMES: u32 = 10;
const DEVELOPING: &str = "Developing Achievements";

#[derive(Clone, Debug)]
pub struct Playing {
    pub username: String,
    pub game: Game,
    pub rich_presence: String,
}

impl Playing {
    pub fn presence(&self, config: &Config) -> Presence {
        self.presence_with(&self.rich_presence, config)
    }

    pub fn preview(&self, config: &Config, developing: bool) -> Activity {
        let current = self.presence(config);
        if current.developing == developing {
            return current.activity;
        }
        let rich_presence = if developing { DEVELOPING } else { "" };
        self.presence_with(rich_presence, config).activity
    }

    fn presence_with(&self, rich_presence: &str, config: &Config) -> Presence {
        let game = &self.game;
        Presence::build(
            config,
            &Session {
                username: &self.username,
                game_id: game.id,
                game: &game.metadata,
                rich_presence,
                progress: game.progress,
                mode: game.mode,
                started_at: Some(game.started_at(config.show_total_playtime)),
            },
        )
    }
}

#[derive(Clone, Debug)]
pub struct Game {
    pub id: u32,
    pub metadata: GameMetadata,
    pub progress: Progress,
    pub mode: Option<PlayMode>,
    achievements: Vec<Achievement>,
    playtime_seconds: Option<u32>,
    loaded_at: OffsetDateTime,
    updated_at: OffsetDateTime,
}

impl Game {
    pub async fn load(
        api: &impl RaApi,
        user: &Credentials,
        id: u32,
        updated_at: OffsetDateTime,
        now: OffsetDateTime,
    ) -> Result<Self, RaError> {
        let info = api.game_info(user, id).await?;
        let metadata = match info.metadata {
            Some(metadata) => metadata,
            None => api.game(user, id).await?,
        };
        let progress = match info.progress {
            Some(progress) => progress,
            None => api.user_progress(user, id).await?,
        };
        let mode = play_mode(api, user, id).await?;
        log_event!(
            Level::INFO,
            Area::Ra,
            "session_active",
            game_id = id,
            console = metadata.console_name.as_str(),
            mode = mode_name(mode),
            playtime_sec = info.playtime_seconds,
        );
        Ok(Self {
            id,
            metadata,
            progress,
            mode,
            achievements: info.achievements,
            playtime_seconds: info.playtime_seconds,
            loaded_at: now,
            updated_at,
        })
    }

    pub async fn refreshed(
        &self,
        api: &impl RaApi,
        user: &Credentials,
        updated_at: OffsetDateTime,
    ) -> Result<Self, RaError> {
        let mut game = self.clone();
        if updated_at == self.updated_at {
            return Ok(game);
        }
        game.updated_at = updated_at;
        game.progress = api.user_progress(user, self.id).await?;
        if game.progress != self.progress {
            let achievements = api.game_info(user, self.id).await?.achievements;
            if !achievements.is_empty() {
                game.achievements = achievements;
            }
        }
        game.mode = play_mode(api, user, self.id).await?;
        if game.mode != self.mode {
            log_event!(
                Level::INFO,
                Area::Ra,
                "play_mode_changed",
                mode = mode_name(game.mode),
            );
        }
        Ok(game)
    }

    pub fn started_at(&self, with_playtime: bool) -> i64 {
        let playtime = self.playtime_seconds.filter(|_| with_playtime);
        self.loaded_at.unix_timestamp() - i64::from(playtime.unwrap_or(0))
    }

    pub fn last_game(&self) -> LastGame {
        let played_since = (self.updated_at - self.loaded_at).whole_seconds().max(0);
        LastGame {
            id: self.id,
            title: self.metadata.title.clone(),
            console_name: self.metadata.console_name.clone(),
            image_icon: self.metadata.image_icon.clone(),
            achievements: self.achievements.clone(),
            mode: self.mode,
            playtime_seconds: self
                .playtime_seconds
                .map(|total| total.saturating_add(u32::try_from(played_since).unwrap_or(0))),
            seen_at: self.updated_at,
        }
    }
}

async fn play_mode(
    api: &impl RaApi,
    user: &Credentials,
    game_id: u32,
) -> Result<Option<PlayMode>, RaError> {
    let mut games = api.recent_games(user, RECENT_GAMES).await?;
    if !games.iter().any(|game| game.game_id == game_id) {
        games.extend(api.player_game(user, game_id).await?);
    }
    Ok(latest_mode(&games))
}

fn mode_name(mode: Option<PlayMode>) -> Option<&'static str> {
    mode.map(|mode| match mode {
        PlayMode::Hardcore => "hardcore",
        PlayMode::Softcore => "softcore",
    })
}
