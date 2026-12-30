use std::collections::{BTreeMap, VecDeque};
use std::future::pending;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use cheevo_core::achievements::{Achievement, Progress, Unlock};
use cheevo_core::config::Config;
use cheevo_core::presence::Activity;
use cheevo_core::ra::{Credentials, GameInfo, GameMetadata, PlayerGame, RaError, UserActivity};
use cheevo_core::secrets::{ApiKey, KeyLocation, KeyStore, KeyStoreError, LegacyKeys};
use cheevo_core::state::AppState;
use cheevo_core::storage::{AppPaths, load_state, save_config};
use cheevo_discord::{PresenceSink, SinkError};
use tempfile::TempDir;
use time::OffsetDateTime;
use time::macros::datetime;
use tokio::time::Instant;

use crate::runtime::{RaApi, Runtime, Snapshot};

pub const NOW: OffsetDateTime = datetime!(2026-09-24 12:00 UTC);
pub const GAME: u32 = 123;

const LONG: Duration = Duration::from_secs(24 * 60 * 60);

type Answer<T> = Result<T, RaError>;

pub fn activity() -> UserActivity {
    UserActivity {
        game: Some((GAME, "Mega Game".to_owned())),
        rich_presence: "Playing Level 1".to_owned(),
        updated_at: Some(NOW),
        visible_role: Some("artist".to_owned()),
        displayable_roles: Some(vec!["artist".to_owned()]),
    }
}

pub fn playing(game_id: u32) -> UserActivity {
    UserActivity {
        game: Some((game_id, "Mega Game".to_owned())),
        ..activity()
    }
}

pub fn pinged(seconds: i64) -> UserActivity {
    UserActivity {
        updated_at: Some(NOW + time::Duration::seconds(seconds)),
        ..activity()
    }
}

pub fn with_roles(visible: Option<&str>, displayable: Option<&[&str]>) -> UserActivity {
    let displayable = displayable.map(|roles| roles.iter().map(ToString::to_string).collect());
    UserActivity {
        visible_role: visible.map(str::to_owned),
        displayable_roles: displayable,
        ..activity()
    }
}

pub fn progress(earned: u32) -> Progress {
    Progress {
        total: 10,
        earned,
        earned_hardcore: 3,
    }
}

pub fn metadata() -> GameMetadata {
    GameMetadata {
        title: "Mega Game".to_owned(),
        console_id: 7,
        console_name: "NES".to_owned(),
        image_icon: Some("/Images/000123.png".to_owned()),
    }
}

pub fn game_info() -> GameInfo {
    GameInfo {
        metadata: Some(metadata()),
        progress: Some(progress(4)),
        playtime_seconds: Some(900),
        achievements: tiles(4),
        details: BTreeMap::new(),
    }
}

pub fn tiles(earned: usize) -> Vec<Achievement> {
    (0..10)
        .map(|index| Achievement {
            unlock: if index < earned {
                Unlock::Hardcore
            } else {
                Unlock::Locked
            },
            badge: (index > 0).then(|| format!("0000{index}")),
        })
        .collect()
}

pub fn unlocked(
    game_id: u32,
    softcore: Option<OffsetDateTime>,
    hardcore: Option<OffsetDateTime>,
) -> PlayerGame {
    PlayerGame {
        game_id,
        last_unlock: softcore,
        last_hardcore_unlock: hardcore,
    }
}

pub struct Answers<T> {
    queued: VecDeque<Answer<T>>,
    default: Answer<T>,
}

impl<T: Clone> Answers<T> {
    fn new(default: T) -> Self {
        Self {
            queued: VecDeque::new(),
            default: Ok(default),
        }
    }

    pub fn always(&mut self, answer: Answer<T>) {
        self.default = answer;
    }

    pub fn first(&mut self, answers: impl IntoIterator<Item = Answer<T>>) {
        self.queued = answers.into_iter().collect();
    }

    fn next(&mut self) -> Answer<T> {
        self.queued
            .pop_front()
            .unwrap_or_else(|| self.default.clone())
    }
}

pub struct Api {
    pub activities: VecDeque<Answer<UserActivity>>,
    pub info: Answers<GameInfo>,
    pub game: Answers<GameMetadata>,
    pub progress: Answers<Progress>,
    pub recent: Answers<Vec<PlayerGame>>,
    pub player_game: Answers<Vec<PlayerGame>>,
    pub permissions: Answers<Option<i64>>,
    pub polls: Vec<Poll>,
    pub users: Vec<Credentials>,
    pub stuck_on: Option<&'static str>,
}

#[derive(Debug)]
pub struct Poll {
    pub at: Instant,
    pub requests: Vec<&'static str>,
}

#[derive(Clone)]
pub struct FakeApi(Arc<Mutex<Api>>);

impl FakeApi {
    pub fn new(activities: impl IntoIterator<Item = Answer<UserActivity>>) -> Self {
        Self(Arc::new(Mutex::new(Api {
            activities: activities.into_iter().collect(),
            info: Answers::new(game_info()),
            game: Answers::new(metadata()),
            progress: Answers::new(progress(4)),
            recent: Answers::new(vec![unlocked(GAME, None, None)]),
            player_game: Answers::new(Vec::new()),
            permissions: Answers::new(Some(1)),
            polls: Vec::new(),
            users: Vec::new(),
            stuck_on: None,
        })))
    }

    pub fn lock(&self) -> MutexGuard<'_, Api> {
        self.0.lock().unwrap()
    }

    async fn answer<T>(
        &self,
        name: &'static str,
        next: impl FnOnce(&mut Api) -> Answer<T>,
    ) -> Answer<T> {
        let answer = {
            let mut api = self.lock();
            api.polls.last_mut().unwrap().requests.push(name);
            (api.stuck_on != Some(name)).then(|| next(&mut api))
        };
        match answer {
            Some(answer) => answer,
            None => pending().await,
        }
    }
}

impl RaApi for FakeApi {
    async fn user_activity(&self, user: &Credentials) -> Answer<UserActivity> {
        let next = {
            let mut api = self.lock();
            let next = api.activities.pop_front();
            if next.is_some() {
                api.users.push(user.clone());
                api.polls.push(Poll {
                    at: Instant::now(),
                    requests: Vec::new(),
                });
            }
            next
        };
        match next {
            Some(answer) => answer,
            None => pending().await,
        }
    }

    async fn permissions(&self, _: &Credentials) -> Answer<Option<i64>> {
        self.answer("permissions", |api| api.permissions.next())
            .await
    }

    async fn game_info(&self, _: &Credentials, _: u32) -> Answer<GameInfo> {
        self.answer("info", |api| api.info.next()).await
    }

    async fn game(&self, _: &Credentials, _: u32) -> Answer<GameMetadata> {
        self.answer("game", |api| api.game.next()).await
    }

    async fn user_progress(&self, _: &Credentials, _: u32) -> Answer<Progress> {
        self.answer("progress", |api| api.progress.next()).await
    }

    async fn recent_games(&self, _: &Credentials, limit: u32) -> Answer<Vec<PlayerGame>> {
        assert_eq!(10, limit);
        self.answer("recent", |api| api.recent.next()).await
    }

    async fn player_game(&self, _: &Credentials, _: u32) -> Answer<Vec<PlayerGame>> {
        self.answer("player_game", |api| api.player_game.next())
            .await
    }
}

#[derive(Default)]
pub struct Discord {
    pub shown: Option<Activity>,
    pub updates: Vec<Activity>,
    pub errors: VecDeque<SinkError>,
}

#[derive(Clone, Default)]
pub struct FakeDiscord(Arc<Mutex<Discord>>);

impl FakeDiscord {
    pub fn lock(&self) -> MutexGuard<'_, Discord> {
        self.0.lock().unwrap()
    }
}

impl PresenceSink for FakeDiscord {
    async fn set(&mut self, activity: &Activity) -> Result<(), SinkError> {
        let mut discord = self.lock();
        if let Some(error) = discord.errors.pop_front() {
            return Err(error);
        }
        discord.shown = Some(activity.clone());
        discord.updates.push(activity.clone());
        Ok(())
    }

    async fn clear(&mut self) {
        self.lock().shown = None;
    }

    fn is_connected(&self) -> bool {
        self.lock().shown.is_some()
    }
}

#[derive(Default)]
pub struct Keys {
    pub key: Option<ApiKey>,
    pub broken: bool,
}

#[derive(Clone, Default)]
pub struct FakeKeys(pub Arc<Mutex<Keys>>);

impl KeyStore for FakeKeys {
    fn load(&self) -> Result<Option<ApiKey>, KeyStoreError> {
        Ok(self.0.lock().unwrap().key.clone())
    }

    fn save(&self, key: &ApiKey) -> Result<(), KeyStoreError> {
        let mut keys = self.0.lock().unwrap();
        if keys.broken {
            return Err(KeyStoreError::NotKept);
        }
        keys.key = Some(key.clone());
        Ok(())
    }

    fn delete(&self) -> Result<(), KeyStoreError> {
        let mut keys = self.0.lock().unwrap();
        if keys.broken {
            return Err(KeyStoreError::NotKept);
        }
        keys.key = None;
        Ok(())
    }

    fn location(&self) -> KeyLocation {
        KeyLocation::Keyring
    }
}

pub struct NoLegacyKeys;

impl LegacyKeys for NoLegacyKeys {
    fn read(&self, _stored: &str) -> Option<ApiKey> {
        None
    }

    fn release(&self, _stored: &str) {}
}

pub struct App {
    pub api: FakeApi,
    pub discord: FakeDiscord,
    pub keys: FakeKeys,
    pub paths: AppPaths,
    pub runtime: Arc<Runtime<FakeApi, FakeDiscord>>,
    _folder: TempDir,
}

impl App {
    pub async fn new(
        activities: impl IntoIterator<Item = Answer<UserActivity>>,
        config: Config,
    ) -> Self {
        let app = Self::unconfigured(activities);
        let config = Config {
            username: "user".to_owned(),
            ..config
        };
        save_config(&app.paths, &config).unwrap();
        app.keys.0.lock().unwrap().key = ApiKey::new("test-api-key");
        app.load().await;
        app
    }

    pub fn unconfigured(activities: impl IntoIterator<Item = Answer<UserActivity>>) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let paths = AppPaths {
            config_dir: folder.path().join("config"),
            log_dir: folder.path().join("logs"),
        };
        let api = FakeApi::new(activities);
        let discord = FakeDiscord::default();
        let keys = FakeKeys::default();
        let sink = discord.clone();
        let started = Instant::now();
        let runtime = Runtime::new(
            paths.clone(),
            Box::new(keys.clone()),
            api.clone(),
            move || sink.clone(),
            move || NOW + started.elapsed(),
        );
        Self {
            api,
            discord,
            keys,
            paths,
            runtime: Arc::new(runtime),
            _folder: folder,
        }
    }

    pub async fn load(&self) {
        self.runtime.load(self.paths.clone(), NoLegacyKeys).await;
    }

    pub async fn finish(&self) -> Vec<Snapshot> {
        let mut snapshots = Vec::new();
        let mut receiver = self.runtime.snapshots();
        self.runtime.connect_saved().await.unwrap();
        let collect = async {
            while receiver.changed().await.is_ok() {
                let snapshot = receiver.borrow_and_update().clone();
                snapshots.push(snapshot);
            }
        };
        let _ = tokio::time::timeout(LONG, collect).await;
        snapshots.retain(|snapshot| snapshot.wait_seconds.is_some());
        snapshots
    }

    pub fn requests(&self) -> Vec<Vec<&'static str>> {
        let api = self.api.lock();
        api.polls.iter().map(|poll| poll.requests.clone()).collect()
    }

    pub fn waits(&self) -> Vec<u64> {
        let api = self.api.lock();
        api.polls
            .windows(2)
            .map(|polls| (polls[1].at - polls[0].at).as_secs())
            .collect()
    }

    pub fn updates(&self) -> Vec<Activity> {
        self.discord.lock().updates.clone()
    }

    pub fn state(&self) -> AppState {
        load_state(&self.paths)
    }
}
