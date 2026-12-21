use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Manager};
use tauri_plugin_updater::{Error, UpdaterExt};
use tokio::task::spawn_blocking;
use tokio::time::timeout;

use crate::updates::{Failure, Reason, Update, UpdateSource};
use crate::{AppRuntime, EXIT_TIMEOUT};

const CHECK_TIMEOUT: Duration = Duration::from_secs(30);
const READ_TIMEOUT: Duration = Duration::from_secs(30);

pub struct TauriUpdater(AppHandle);

impl TauriUpdater {
    pub fn new(app: &AppHandle) -> Option<Self> {
        let config = app.config().plugins.0.get("updater")?;
        let endpoints = config.get("endpoints")?.as_array()?;
        (!endpoints.is_empty()).then(|| Self(app.clone()))
    }
}

#[derive(Clone)]
pub struct TauriUpdate {
    app: AppHandle,
    update: tauri_plugin_updater::Update,
}

impl UpdateSource for TauriUpdater {
    type Update = TauriUpdate;

    async fn check(&self) -> Result<Option<TauriUpdate>, String> {
        let updater = self
            .0
            .updater_builder()
            .configure_client(|client| client.read_timeout(READ_TIMEOUT))
            .build()
            .map_err(|error| error.to_string())?;
        let found = timeout(CHECK_TIMEOUT, updater.check())
            .await
            .map_err(|_| "timed out".to_owned())?
            .map_err(|error| error.to_string())?;
        Ok(found.map(|update| TauriUpdate {
            app: self.0.clone(),
            update,
        }))
    }
}

impl Update for TauriUpdate {
    fn version(&self) -> &str {
        &self.update.version
    }

    async fn install(&self, progress: impl Fn(Option<u8>) + Send + Sync) -> Result<(), Failure> {
        let received = AtomicUsize::new(0);
        let on_chunk = |length, total| {
            let received = received.fetch_add(length, Ordering::Relaxed) + length;
            progress(percent(received, total));
        };
        let bytes = self
            .update
            .download(on_chunk, || {})
            .await
            .map_err(failure)?;

        let runtime = self.app.state::<AppRuntime>();
        let was_running = runtime.snapshot().status.is_running();
        let _ = timeout(EXIT_TIMEOUT, runtime.disconnect()).await;
        let update = self.update.clone();
        let installed = match spawn_blocking(move || update.install(bytes)).await {
            Ok(installed) => installed.map_err(failure),
            Err(error) => Err(Failure {
                reason: Reason::NotInstalled,
                detail: error.to_string(),
            }),
        };
        if installed.is_ok() {
            self.app.request_restart();
        } else if was_running {
            let _ = runtime.connect_saved().await;
        }
        installed
    }
}

fn percent(received: usize, total: Option<u64>) -> Option<u8> {
    let total = total.filter(|total| *total > 0)?;
    u8::try_from(received as u64 * 100 / total)
        .ok()
        .map(|percent| percent.min(100))
}

#[allow(clippy::needless_pass_by_value)]
fn failure(error: Error) -> Failure {
    let reason = match error {
        Error::Reqwest(_) | Error::Network(_) => Reason::Interrupted,
        Error::Minisign(_)
        | Error::Base64(_)
        | Error::SignatureUtf8(_)
        | Error::SignedVersionMismatch { .. }
        | Error::MissingSignedVersion => Reason::WrongSignature,
        _ => Reason::NotInstalled,
    };
    Failure {
        reason,
        detail: error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_progress_is_a_percentage_when_the_size_is_known() {
        assert_eq!(Some(0), percent(9, Some(1000)));
        assert_eq!(Some(50), percent(500, Some(1000)));
        assert_eq!(Some(100), percent(1000, Some(1000)));
        assert_eq!(None, percent(500, None));
        assert_eq!(None, percent(500, Some(0)));
    }

    #[test]
    fn every_failure_has_a_reason() {
        let io = std::io::Error::other("disk full");
        for (error, reason) in [
            (Error::Network("404".to_owned()), Reason::Interrupted),
            (
                Error::SignatureUtf8("broken".to_owned()),
                Reason::WrongSignature,
            ),
            (Error::Io(io), Reason::NotInstalled),
            (Error::AuthenticationFailed, Reason::NotInstalled),
        ] {
            assert_eq!(reason, failure(error).reason);
        }
    }
}
