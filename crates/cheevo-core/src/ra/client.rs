use std::collections::BTreeMap;
use std::time::Duration;

use reqwest::header::ACCEPT;
use reqwest::{Client, RequestBuilder, redirect};
use serde::Serialize;
use serde_json::{Map, Value};

use super::models::{
    GameInfo, GameMetadata, PlayerGame, UserActivity, entries, leaderboards,
    progress_from_user_progress, standings,
};
use super::quote;
use crate::achievements::Progress;
use crate::config::to_int;
use crate::leaderboards::{Leaderboard, Standing};
use crate::popup::Points;
use crate::secrets::ApiKey;

const V1_URL: &str = "https://retroachievements.org/API";
const V2_URL: &str = "https://api.retroachievements.org/v2";
const USER_AGENT: &str = concat!("CheevoPresence/", env!("CARGO_PKG_VERSION"));
const TIMEOUT: Duration = Duration::from_secs(10);
const MAX_REDIRECTS: usize = 5;
const MAX_LEADERBOARDS: u32 = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, thiserror::Error)]
#[serde(tag = "kind", content = "code", rename_all = "snake_case")]
pub enum RaError {
    #[error("API error: request timed out")]
    Timeout,
    #[error("API error: network unavailable")]
    Network,
    #[error("Invalid Web API Key")]
    InvalidKey,
    #[error("API error: HTTP {0}")]
    Status(u16),
    #[error("API error: unexpected response")]
    UnexpectedResponse,
    #[error("API error: request failed")]
    Failed,
}

impl From<reqwest::Error> for RaError {
    fn from(error: reqwest::Error) -> Self {
        if error.is_timeout() {
            Self::Timeout
        } else if error.is_connect() || error.is_request() || error.is_body() {
            Self::Network
        } else {
            Self::Failed
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Credentials {
    pub username: String,
    pub key: ApiKey,
}

#[derive(Clone, Debug)]
pub struct RaClient {
    http: Client,
    v1_url: String,
    v2_url: String,
}

impl RaClient {
    pub fn new() -> Result<Self, RaError> {
        Self::with_urls(V1_URL, V2_URL, TIMEOUT)
    }

    pub fn with_urls(v1_url: &str, v2_url: &str, timeout: Duration) -> Result<Self, RaError> {
        let http = Client::builder()
            .user_agent(USER_AGENT)
            .timeout(timeout)
            .redirect(redirect::Policy::custom(follow_on_the_same_server))
            .build()?;
        Ok(Self {
            http,
            v1_url: v1_url.trim_end_matches('/').to_owned(),
            v2_url: v2_url.trim_end_matches('/').to_owned(),
        })
    }

    pub async fn user_activity(&self, user: &Credentials) -> Result<UserActivity, RaError> {
        let request = self.v2(user, "").query(&[
            (
                "fields[users]",
                "richPresence,richPresenceUpdatedAt,visibleRole,displayableRoles,lastGame",
            ),
            ("include", "lastGame"),
            ("fields[games]", "title"),
        ]);
        UserActivity::parse(&fetch(request).await?)
    }

    pub async fn recent_games(
        &self,
        user: &Credentials,
        limit: u32,
    ) -> Result<Vec<PlayerGame>, RaError> {
        self.player_games(user, None, limit).await
    }

    pub async fn player_game(
        &self,
        user: &Credentials,
        game_id: u32,
    ) -> Result<Vec<PlayerGame>, RaError> {
        self.player_games(user, Some(game_id), 1).await
    }

    pub async fn permissions(&self, user: &Credentials) -> Result<Option<i64>, RaError> {
        let profile = fetch(self.v1(user, "API_GetUserProfile.php", "u")).await?;
        Ok(profile.get("Permissions").and_then(to_int))
    }

    pub async fn points(&self, user: &Credentials) -> Result<Points, RaError> {
        let profile = fetch(self.v1(user, "API_GetUserProfile.php", "u")).await?;
        let points = |key: &str| {
            profile
                .get(key)
                .and_then(to_int)
                .and_then(|points| u32::try_from(points).ok())
                .ok_or(RaError::UnexpectedResponse)
        };
        Ok(Points {
            hardcore: points("TotalPoints")?,
            softcore: points("TotalSoftcorePoints")?,
        })
    }

    pub async fn game(&self, user: &Credentials, game_id: u32) -> Result<GameMetadata, RaError> {
        let request = self
            .v1(user, "API_GetGame.php", "z")
            .query(&[("i", game_id)]);
        GameMetadata::parse(&fetch(request).await?).ok_or(RaError::UnexpectedResponse)
    }

    pub async fn user_progress(
        &self,
        user: &Credentials,
        game_id: u32,
    ) -> Result<Progress, RaError> {
        let request = self
            .v1(user, "API_GetUserProgress.php", "u")
            .query(&[("i", game_id)]);
        progress_from_user_progress(&fetch(request).await?, game_id)
            .ok_or(RaError::UnexpectedResponse)
    }

    pub async fn game_info(&self, user: &Credentials, game_id: u32) -> Result<GameInfo, RaError> {
        let request = self
            .v1(user, "API_GetGameInfoAndUserProgress.php", "u")
            .query(&[("g", game_id)]);
        Ok(GameInfo::parse(&fetch(request).await?))
    }

    pub async fn leaderboards(
        &self,
        user: &Credentials,
        game_id: u32,
    ) -> Result<BTreeMap<u32, Leaderboard>, RaError> {
        let request = self
            .v1(user, "API_GetGameLeaderboards.php", "z")
            .query(&[("i", game_id), ("c", MAX_LEADERBOARDS)]);
        leaderboards(&fetch(request).await?)
    }

    pub async fn standings(
        &self,
        user: &Credentials,
        game_id: u32,
    ) -> Result<BTreeMap<u32, Standing>, RaError> {
        let request = self
            .v1(user, "API_GetUserGameLeaderboards.php", "u")
            .query(&[("i", game_id), ("c", MAX_LEADERBOARDS)]);
        standings(&fetch(request).await?)
    }

    pub async fn leaderboard_entries(
        &self,
        user: &Credentials,
        leaderboard_id: u32,
    ) -> Result<u32, RaError> {
        let request = self
            .v1(user, "API_GetLeaderboardEntries.php", "z")
            .query(&[("i", leaderboard_id), ("c", 1)]);
        entries(&fetch(request).await?)
    }

    async fn player_games(
        &self,
        user: &Credentials,
        game_id: Option<u32>,
        limit: u32,
    ) -> Result<Vec<PlayerGame>, RaError> {
        let mut request = self
            .v2(user, "/player-games")
            .query(&[
                (
                    "fields[player-games]",
                    "lastUnlockAt,lastUnlockHardcoreAt,game",
                ),
                ("include", "game"),
                ("fields[games]", ""),
                ("sort", "-lastPlayedAt"),
                ("page[number]", "1"),
            ])
            .query(&[("page[size]", limit)]);
        if let Some(game_id) = game_id {
            request = request.query(&[("filter[gameId]", game_id)]);
        }
        PlayerGame::parse_all(&fetch(request).await?)
    }

    fn v1(&self, user: &Credentials, endpoint: &str, user_parameter: &str) -> RequestBuilder {
        self.http
            .get(format!("{}/{endpoint}", self.v1_url))
            .query(&[
                (user_parameter, user.username.as_str()),
                ("y", user.key.expose()),
            ])
    }

    fn v2(&self, user: &Credentials, path: &str) -> RequestBuilder {
        self.http
            .get(format!(
                "{}/users/{}{path}",
                self.v2_url,
                quote(&user.username)
            ))
            .header("X-API-Key", user.key.expose())
            .header(ACCEPT, "application/vnd.api+json")
    }
}

async fn fetch(request: RequestBuilder) -> Result<Map<String, Value>, RaError> {
    let response = request.send().await?;
    match response.status().as_u16() {
        200..=299 => {}
        401 => return Err(RaError::InvalidKey),
        status => return Err(RaError::Status(status)),
    }
    match serde_json::from_slice(&response.bytes().await?) {
        Ok(Value::Object(fields)) => Ok(fields),
        _ => Err(RaError::UnexpectedResponse),
    }
}

fn follow_on_the_same_server(attempt: redirect::Attempt) -> redirect::Action {
    let same_server = attempt
        .previous()
        .last()
        .is_some_and(|previous| previous.origin() == attempt.url().origin());
    if same_server && attempt.previous().len() <= MAX_REDIRECTS {
        attempt.follow()
    } else {
        attempt.stop()
    }
}
