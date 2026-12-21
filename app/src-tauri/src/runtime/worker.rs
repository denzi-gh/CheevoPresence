use std::sync::Arc;
use std::time::Duration;

use cheevo_core::config::Config;
use cheevo_core::log::Area;
use cheevo_core::log::tracing::Level;
use cheevo_core::log_event;
use cheevo_core::presence::{Presence, Session};
use cheevo_core::ra::{Credentials, RaError, UserActivity};
use cheevo_core::roles::{ForcedRole, Role, needs_permissions, resolve_dev_mode, resolve_role};
use cheevo_discord::{PresenceSink, SinkError};
use time::OffsetDateTime;

use super::Shared;
use super::api::RaApi;
use super::session::Game;
use super::status::Status;

const RETRY_SECONDS: u32 = 60;

pub struct Worker<A, S> {
    user: Credentials,
    api: A,
    sink: S,
    shared: Arc<Shared>,
    forced_role: Option<ForcedRole>,
    permissions: Option<Option<i64>>,
    roles: Option<(Option<Role>, bool)>,
    game: Option<Game>,
    presence: Option<Presence>,
    failures: u32,
    status: Status,
}

impl<A: RaApi, S: PresenceSink> Worker<A, S> {
    pub fn new(
        user: Credentials,
        api: A,
        sink: S,
        shared: Arc<Shared>,
        forced_role: Option<ForcedRole>,
    ) -> Self {
        Self {
            user,
            api,
            sink,
            shared,
            forced_role,
            permissions: None,
            roles: None,
            game: None,
            presence: None,
            failures: 0,
            status: Status::Starting,
        }
    }

    pub async fn run(&mut self) {
        let config = self.config();
        log_event!(
            Level::INFO,
            Area::Worker,
            "started",
            interval_sec = config.interval,
            clear_after_min = config.clear_after.minutes(),
        );
        loop {
            let status = self.poll().await;
            if status != Status::Shown {
                self.presence = None;
                self.sink.clear().await;
            }
            let wait = match status {
                Status::RaFailed { .. } => RETRY_SECONDS,
                _ => self.config().interval,
            };
            self.publish(status, wait);
            tokio::select! {
                () = tokio::time::sleep(Duration::from_secs(wait.into())) => {}
                () = self.shared.wake.notified() => {
                    log_event!(Level::INFO, Area::Worker, "woken");
                }
            }
        }
    }

    pub async fn finish(mut self) {
        self.shared.show(Status::Stopped);
        self.sink.clear().await;
        log_event!(Level::INFO, Area::Worker, "stopped");
    }

    async fn poll(&mut self) -> Status {
        match self.check().await {
            Ok(status) => {
                self.failures = 0;
                status
            }
            Err(error) => {
                self.failures += 1;
                if error == RaError::InvalidKey {
                    self.roles = Some((None, false));
                }
                log_event!(
                    Level::WARN,
                    Area::Ra,
                    "request_failed",
                    detail = error.to_string(),
                    consecutive_errors = self.failures,
                    retry_sec = RETRY_SECONDS,
                );
                Status::RaFailed { error }
            }
        }
    }

    async fn check(&mut self) -> Result<Status, RaError> {
        let activity = self.api.user_activity(&self.user).await?;
        self.update_roles(&activity).await?;
        if self.status == Status::Starting || self.failures > 0 {
            log_event!(Level::INFO, Area::Ra, "connection_succeeded");
        }
        let Some((game_id, title)) = activity.game else {
            self.game = None;
            return Ok(Status::NotPlaying);
        };
        let Some(updated_at) = activity.updated_at.filter(|at| self.is_active(*at)) else {
            self.game = None;
            return Ok(Status::NotActive);
        };
        let mut game = match &self.game {
            Some(game) if game.id == game_id => {
                game.refreshed(&self.api, &self.user, updated_at).await?
            }
            _ => {
                let now = self.shared.now();
                Game::load(&self.api, &self.user, game_id, updated_at, now).await?
            }
        };
        game.metadata.title = title;
        let last_game = game.last_game();
        self.shared
            .update_state(|state| state.last_game = Some(last_game));
        let presence = self.build_presence(&game, &activity.rich_presence);
        self.game = Some(game);
        Ok(self.show(presence).await)
    }

    fn build_presence(&self, game: &Game, rich_presence: &str) -> Presence {
        let config = self.config();
        Presence::build(
            &config,
            &Session {
                username: &self.user.username,
                game_id: game.id,
                game: &game.metadata,
                rich_presence,
                progress: game.progress,
                mode: game.mode,
                started_at: Some(game.started_at(config.show_total_playtime)),
            },
        )
    }

    async fn show(&mut self, presence: Presence) -> Status {
        match self.sink.set(&presence.activity).await {
            Ok(()) => {
                log_event!(Level::DEBUG, Area::Discord, "presence_update_succeeded");
                self.presence = Some(presence);
                Status::Shown
            }
            Err(error) => {
                log_event!(
                    Level::WARN,
                    Area::Discord,
                    "presence_update_failed",
                    detail = error.to_string(),
                );
                match error {
                    SinkError::NotOpen | SinkError::NoAnswer => Status::DiscordNotOpen,
                    SinkError::Refused(_) => Status::DiscordRefused,
                }
            }
        }
    }

    async fn update_roles(&mut self, activity: &UserActivity) -> Result<(), RaError> {
        let visible = activity.visible_role.as_deref();
        let displayable = activity.displayable_roles.as_deref();
        if self.permissions.is_none() && needs_permissions(visible, displayable, self.forced_role) {
            self.permissions = Some(self.api.permissions(&self.user).await?);
        }
        let permissions = self.permissions.flatten();
        let role = resolve_role(permissions, visible, self.forced_role);
        let dev_mode = resolve_dev_mode(permissions, displayable, self.forced_role);
        self.roles = Some((role, dev_mode));
        self.shared.update_state(|state| state.role = role);
        Ok(())
    }

    fn is_active(&self, updated_at: OffsetDateTime) -> bool {
        self.config().clear_after.minutes().is_none_or(|minutes| {
            self.shared.now() - updated_at <= time::Duration::minutes(minutes.into())
        })
    }

    fn publish(&mut self, status: Status, wait: u32) {
        let changed = self.status != status;
        self.status = status;
        self.shared.publish(|snapshot| {
            snapshot.status = status;
            snapshot.wait_seconds = Some(wait);
            snapshot.presence.clone_from(&self.presence);
            if let Some(roles) = self.roles {
                (snapshot.role, snapshot.dev_mode) = roles;
            }
            if changed {
                log_event!(
                    Level::INFO,
                    Area::Worker,
                    "status_changed",
                    status = snapshot.headline(),
                );
            }
        });
    }

    fn config(&self) -> Config {
        self.shared.config.borrow().clone()
    }
}
