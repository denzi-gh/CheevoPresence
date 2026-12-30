mod api;
mod session;
mod status;
#[cfg(test)]
mod tests;
mod worker;

use std::io;
use std::sync::{Arc, Mutex, PoisonError};

use cheevo_core::config::Config;
use cheevo_core::log::Area;
use cheevo_core::log::tracing::Level;
use cheevo_core::log_event;
use cheevo_core::presence::Activity;
use cheevo_core::ra::Credentials;
use cheevo_core::roles::{ForcedRole, Role};
use cheevo_core::secrets::{ApiKey, KeyLocation, KeyStore, LegacyKeys};
use cheevo_core::settings::{KeyState, Settings, load_settings};
use cheevo_core::state::AppState;
use cheevo_core::storage::{AppPaths, load_state, save_config, save_state};
use cheevo_discord::PresenceSink;
use serde::Serialize;
use time::OffsetDateTime;
use tokio::sync::{Mutex as AsyncMutex, Notify, oneshot, watch};
use tokio::task::{JoinHandle, spawn_blocking};

pub use api::RaApi;
use session::Playing;
pub use status::{Light, Snapshot, Status};
use worker::Worker;

type Clock = Box<dyn Fn() -> OffsetDateTime + Send + Sync>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, thiserror::Error)]
#[serde(rename_all = "snake_case")]
pub enum ConnectError {
    #[error("Username or API Key missing")]
    MissingCredentials,
    #[error("Could not write the configuration file")]
    NotSaved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, thiserror::Error)]
#[serde(rename_all = "snake_case")]
pub enum SignOutError {
    #[error("Could not remove the API key")]
    KeyNotRemoved,
    #[error("Could not write the configuration file")]
    NotSaved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SavedKey {
    Saved,
    NotKept,
    Missing,
    Unreadable,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Account {
    pub username: String,
    pub key: SavedKey,
    pub key_location: KeyLocation,
}

pub struct Runtime<A, S> {
    api: A,
    new_sink: Box<dyn Fn() -> S + Send + Sync>,
    keys: Arc<dyn KeyStore>,
    shared: Arc<Shared>,
    key: Mutex<KeyState>,
    loaded: watch::Sender<bool>,
    running: AsyncMutex<Option<Running>>,
}

struct Running {
    stop: oneshot::Sender<()>,
    task: JoinHandle<()>,
}

impl<A: RaApi, S: PresenceSink + 'static> Runtime<A, S> {
    pub fn new(
        paths: AppPaths,
        keys: Box<dyn KeyStore>,
        api: A,
        new_sink: impl Fn() -> S + Send + Sync + 'static,
        clock: impl Fn() -> OffsetDateTime + Send + Sync + 'static,
    ) -> Self {
        Self {
            api,
            new_sink: Box::new(new_sink),
            keys: Arc::from(keys),
            shared: Arc::new(Shared::new(paths, Box::new(clock))),
            key: Mutex::new(KeyState::Missing),
            loaded: watch::Sender::new(false),
            running: AsyncMutex::new(None),
        }
    }

    pub async fn load(&self, old_paths: AppPaths, legacy: impl LegacyKeys + Send + 'static) {
        let paths = self.shared.paths.clone();
        let keys = Arc::clone(&self.keys);
        let loading =
            spawn_blocking(move || load_settings(&paths, &old_paths, keys.as_ref(), &legacy));
        if let Ok(Settings { config, key }) = loading.await {
            self.shared.config.send_replace(config);
            *lock(&self.key) = key;
        }
        self.loaded.send_replace(true);
    }

    pub async fn settings(&self) -> Config {
        self.wait_until_loaded().await;
        self.shared.config.borrow().clone()
    }

    pub async fn save_settings(&self, settings: Config) -> io::Result<()> {
        self.wait_until_loaded().await;
        let _running = self.running.lock().await;
        let settings = Config {
            username: self.shared.config.borrow().username.clone(),
            ..settings
        };
        save_config(&self.shared.paths, &settings)?;
        self.shared.config.send_replace(settings);
        Ok(())
    }

    pub async fn connect(&self, username: &str, key: Option<&str>) -> Result<(), ConnectError> {
        self.wait_until_loaded().await;
        let mut running = self.running.lock().await;
        stop(&mut running).await;
        if let Some(key) = key.and_then(ApiKey::new) {
            self.keep(key).await;
        }
        let username = username.trim();
        if username != self.shared.config.borrow().username {
            let mut settings = self.shared.config.borrow().clone();
            username.clone_into(&mut settings.username);
            save_config(&self.shared.paths, &settings).map_err(|_| ConnectError::NotSaved)?;
            self.shared.config.send_replace(settings);
            self.shared.forget_account();
        }
        self.start(&mut running)
    }

    pub async fn connect_saved(&self) -> Result<(), ConnectError> {
        self.wait_until_loaded().await;
        let mut running = self.running.lock().await;
        if running.is_some() {
            return Ok(());
        }
        self.start(&mut running)
    }

    pub async fn sign_out(&self) -> Result<(), SignOutError> {
        self.wait_until_loaded().await;
        let mut running = self.running.lock().await;
        stop(&mut running).await;
        let keys = Arc::clone(&self.keys);
        let removed = spawn_blocking(move || keys.delete()).await;
        if !matches!(removed, Ok(Ok(()))) {
            log_event!(Level::WARN, Area::Config, "key_not_removed");
            return Err(SignOutError::KeyNotRemoved);
        }
        *lock(&self.key) = KeyState::Missing;
        let settings = Config {
            username: String::new(),
            ..self.shared.config.borrow().clone()
        };
        save_config(&self.shared.paths, &settings).map_err(|_| SignOutError::NotSaved)?;
        self.shared.config.send_replace(settings);
        self.shared.forget_account();
        self.shared.show(Status::MissingCredentials);
        Ok(())
    }

    pub async fn account(&self) -> Account {
        self.wait_until_loaded().await;
        let username = self.shared.config.borrow().username.clone();
        let key = match *lock(&self.key) {
            KeyState::Ready(_) => SavedKey::Saved,
            KeyState::NotKept(_) => SavedKey::NotKept,
            KeyState::Missing => SavedKey::Missing,
            KeyState::Unreadable => SavedKey::Unreadable,
        };
        Account {
            username,
            key,
            key_location: self.keys.location(),
        }
    }

    pub fn credentials(&self) -> Option<Credentials> {
        let username = self.shared.config.borrow().username.clone();
        let key = self.saved_key()?;
        (!username.is_empty()).then_some(Credentials { username, key })
    }

    pub fn saved_key(&self) -> Option<ApiKey> {
        lock(&self.key).key().cloned()
    }

    pub fn preview(&self, settings: &Config, developing: bool) -> Option<Activity> {
        let playing = lock(&self.shared.playing);
        playing
            .as_ref()
            .map(|playing| playing.preview(settings, developing))
    }

    pub async fn disconnect(&self) {
        stop(&mut *self.running.lock().await).await;
    }

    pub fn try_now(&self) {
        self.shared.wake.notify_waiters();
    }

    pub fn snapshot(&self) -> Snapshot {
        self.shared.snapshot.borrow().clone()
    }

    pub fn snapshots(&self) -> watch::Receiver<Snapshot> {
        self.shared.snapshot.subscribe()
    }

    pub fn last_update_check(&self) -> Option<OffsetDateTime> {
        lock(&self.shared.state).last_update_check
    }

    pub fn keep_update_check(&self, checked_at: OffsetDateTime) {
        self.shared
            .update_state(|state| state.last_update_check = Some(checked_at));
    }

    pub fn announce_once(&self, version: &str) -> bool {
        let mut new = false;
        self.shared.update_state(|state| {
            new = state.notified_version.as_deref() != Some(version);
            state.notified_version = Some(version.to_owned());
        });
        new
    }

    pub fn configs(&self) -> watch::Receiver<Config> {
        self.shared.config.subscribe()
    }

    async fn wait_until_loaded(&self) {
        let _ = self.loaded.subscribe().wait_for(|loaded| *loaded).await;
    }

    async fn keep(&self, key: ApiKey) {
        let keys = Arc::clone(&self.keys);
        let kept = key.clone();
        let saved = spawn_blocking(move || keys.save(&kept)).await;
        *lock(&self.key) = match saved {
            Ok(Ok(())) => KeyState::Ready(key),
            _ => {
                log_event!(Level::WARN, Area::Config, "key_not_kept");
                KeyState::NotKept(key)
            }
        };
    }

    fn start(&self, running: &mut Option<Running>) -> Result<(), ConnectError> {
        let username = self.shared.config.borrow().username.clone();
        let key = lock(&self.key).key().cloned();
        let (false, Some(key)) = (username.is_empty(), key) else {
            log_event!(
                Level::INFO,
                Area::Worker,
                "start_skipped",
                reason = "missing_credentials",
            );
            self.shared.show(Status::MissingCredentials);
            return Err(ConnectError::MissingCredentials);
        };
        self.shared.show(Status::Starting);
        let mut worker = Worker::new(
            Credentials { username, key },
            self.api.clone(),
            (self.new_sink)(),
            Arc::clone(&self.shared),
            ForcedRole::from_env(),
        );
        let (stop, stopped) = oneshot::channel();
        let task = tokio::spawn(async move {
            tokio::select! {
                biased;
                _ = stopped => {}
                () = worker.run() => {}
            }
            worker.finish().await;
        });
        *running = Some(Running { stop, task });
        Ok(())
    }
}

async fn stop(running: &mut Option<Running>) {
    if let Some(Running { stop, task }) = running.take() {
        let _ = stop.send(());
        let _ = task.await;
    }
}

struct Shared {
    paths: AppPaths,
    clock: Clock,
    config: watch::Sender<Config>,
    snapshot: watch::Sender<Snapshot>,
    state: Mutex<AppState>,
    playing: Mutex<Option<Playing>>,
    wake: Notify,
}

impl Shared {
    fn new(paths: AppPaths, clock: Clock) -> Self {
        let state = load_state(&paths);
        let mut snapshot = Snapshot {
            status: Status::Starting,
            role: state.role,
            dev_mode: state.role.is_some_and(Role::grants_dev_mode),
            ..Snapshot::default()
        };
        snapshot.set_last_game(state.last_game.as_ref());
        Self {
            paths,
            clock,
            config: watch::Sender::default(),
            snapshot: watch::Sender::new(snapshot),
            state: Mutex::new(state),
            playing: Mutex::new(None),
            wake: Notify::new(),
        }
    }

    fn now(&self) -> OffsetDateTime {
        (self.clock)()
    }

    fn show(&self, status: Status) {
        *lock(&self.playing) = None;
        self.publish(|snapshot| {
            snapshot.status = status;
            snapshot.wait_seconds = None;
            snapshot.presence = None;
            snapshot.rich_presence = None;
        });
    }

    fn publish(&self, change: impl FnOnce(&mut Snapshot)) {
        self.snapshot.send_if_modified(|snapshot| {
            let before = snapshot.clone();
            change(snapshot);
            snapshot.set_last_game(lock(&self.state).last_game.as_ref());
            *snapshot != before
        });
    }

    fn update_state(&self, change: impl FnOnce(&mut AppState)) {
        let mut state = lock(&self.state);
        let before = state.clone();
        change(&mut state);
        if *state != before
            && let Err(error) = save_state(&self.paths, &state)
        {
            log_event!(
                Level::WARN,
                Area::Config,
                "state_not_saved",
                error_type = error.kind().to_string(),
            );
        }
    }

    fn forget_account(&self) {
        self.update_state(|state| {
            state.last_game = None;
            state.role = None;
        });
        self.publish(|snapshot| {
            snapshot.role = None;
            snapshot.dev_mode = false;
        });
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
