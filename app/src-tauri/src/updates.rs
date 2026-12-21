use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use cheevo_core::log::Area;
use cheevo_core::log::tracing::Level;
use cheevo_core::log_event;
use serde::Serialize;
use time::OffsetDateTime;
use tokio::sync::{Mutex as AsyncMutex, watch};
use tokio::time::sleep;

const EVERY: Duration = Duration::from_secs(6 * 60 * 60);
const RETRY: Duration = Duration::from_secs(15 * 60);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    Interrupted,
    WrongSignature,
    NotInstalled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub reason: Reason,
    pub detail: String,
}

pub trait UpdateSource: Send + Sync {
    type Update: Update;

    fn check(&self) -> impl Future<Output = Result<Option<Self::Update>, String>> + Send;
}

pub trait Update: Clone + Send + Sync {
    fn version(&self) -> &str;

    fn install(
        &self,
        progress: impl Fn(Option<u8>) + Send + Sync,
    ) -> impl Future<Output = Result<(), Failure>> + Send;
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UpdateStatus {
    Off,
    Checking,
    UpToDate,
    NotChecked,
    Available {
        version: String,
    },
    Downloading {
        version: String,
        percent: Option<u8>,
    },
    Failed {
        version: String,
        reason: Reason,
    },
}

impl UpdateStatus {
    pub fn version(&self) -> Option<&str> {
        match self {
            Self::Available { version }
            | Self::Downloading { version, .. }
            | Self::Failed { version, .. } => Some(version),
            Self::Off | Self::Checking | Self::UpToDate | Self::NotChecked => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct UpdateView {
    pub status: UpdateStatus,
    #[serde(with = "time::serde::rfc3339::option")]
    pub last_check: Option<OffsetDateTime>,
}

pub struct Updates<S: UpdateSource> {
    source: Option<S>,
    found: Mutex<Option<S::Update>>,
    view: watch::Sender<UpdateView>,
    busy: AsyncMutex<()>,
}

impl<S: UpdateSource> Updates<S> {
    pub fn new(source: Option<S>, last_check: Option<OffsetDateTime>) -> Self {
        let status = if source.is_some() {
            UpdateStatus::Checking
        } else {
            UpdateStatus::Off
        };
        Self {
            source,
            found: Mutex::new(None),
            view: watch::Sender::new(UpdateView { status, last_check }),
            busy: AsyncMutex::new(()),
        }
    }

    pub fn view(&self) -> UpdateView {
        self.view.borrow().clone()
    }

    pub fn views(&self) -> watch::Receiver<UpdateView> {
        self.view.subscribe()
    }

    pub async fn run(&self) {
        if self.source.is_none() {
            return;
        }
        loop {
            let answered = self.check().await;
            sleep(if answered { EVERY } else { RETRY }).await;
        }
    }

    pub async fn check(&self) -> bool {
        let (Some(source), Ok(_busy)) = (&self.source, self.busy.try_lock()) else {
            return true;
        };
        let pending = self.view.borrow().status.version().is_some();
        if !pending {
            self.show(UpdateStatus::Checking);
        }
        match source.check().await {
            Ok(found) => {
                let status = match &found {
                    Some(update) => UpdateStatus::Available {
                        version: update.version().to_owned(),
                    },
                    None => UpdateStatus::UpToDate,
                };
                log_event!(
                    Level::INFO,
                    Area::Update,
                    "check_succeeded",
                    latest_version = status.version(),
                );
                *self.found.lock().unwrap_or_else(PoisonError::into_inner) = found;
                self.view.send_replace(UpdateView {
                    status,
                    last_check: Some(OffsetDateTime::now_utc()),
                });
                true
            }
            Err(detail) => {
                log_event!(Level::WARN, Area::Update, "check_failed", detail = detail);
                if !pending {
                    self.show(UpdateStatus::NotChecked);
                }
                false
            }
        }
    }

    pub async fn install(&self) {
        if matches!(self.view.borrow().status, UpdateStatus::Downloading { .. }) {
            return;
        }
        let _busy = self.busy.lock().await;
        let Some(update) = self.found() else {
            return;
        };
        let version = update.version().to_owned();
        log_event!(
            Level::INFO,
            Area::Update,
            "install_started",
            version = version.clone(),
        );
        let downloading = |percent| {
            self.show(UpdateStatus::Downloading {
                version: version.clone(),
                percent,
            });
        };
        downloading(None);
        if let Err(Failure { reason, detail }) = update.install(downloading).await {
            log_event!(
                Level::WARN,
                Area::Update,
                "install_failed",
                version = version.clone(),
                detail = detail,
            );
            self.show(UpdateStatus::Failed { version, reason });
        }
    }

    fn found(&self) -> Option<S::Update> {
        let found = self.found.lock().unwrap_or_else(PoisonError::into_inner);
        found.clone()
    }

    fn show(&self, status: UpdateStatus) {
        self.view.send_if_modified(|view| {
            let changed = view.status != status;
            view.status = status;
            changed
        });
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use tokio::time::{Instant, timeout};

    use super::*;

    #[derive(Clone)]
    struct FakeUpdate {
        version: &'static str,
        progress: Vec<Option<u8>>,
        failure: Option<Failure>,
        seen: Arc<Mutex<Vec<UpdateStatus>>>,
        views: watch::Receiver<UpdateView>,
        installs: Arc<AtomicUsize>,
    }

    impl Update for FakeUpdate {
        fn version(&self) -> &str {
            self.version
        }

        async fn install(
            &self,
            progress: impl Fn(Option<u8>) + Send + Sync,
        ) -> Result<(), Failure> {
            self.installs.fetch_add(1, Ordering::SeqCst);
            for percent in &self.progress {
                progress(*percent);
                let status = self.views.borrow().status.clone();
                self.seen.lock().unwrap().push(status);
            }
            sleep(Duration::from_secs(1)).await;
            self.failure.clone().map_or(Ok(()), Err)
        }
    }

    type Answer = Result<Option<&'static str>, String>;

    struct FakeSource {
        answers: Mutex<Vec<Answer>>,
        checks: Arc<Mutex<Vec<Instant>>>,
        failure: Option<Failure>,
        seen: Arc<Mutex<Vec<UpdateStatus>>>,
        views: Mutex<Option<watch::Receiver<UpdateView>>>,
        installs: Arc<AtomicUsize>,
    }

    impl UpdateSource for FakeSource {
        type Update = FakeUpdate;

        async fn check(&self) -> Result<Option<FakeUpdate>, String> {
            self.checks.lock().unwrap().push(Instant::now());
            sleep(Duration::from_millis(1)).await;
            let mut answers = self.answers.lock().unwrap();
            let answer = if answers.len() > 1 {
                answers.remove(0)
            } else {
                answers[0].clone()
            };
            Ok(answer?.map(|version| FakeUpdate {
                version,
                progress: vec![Some(0), Some(40), Some(100)],
                failure: self.failure.clone(),
                seen: Arc::clone(&self.seen),
                views: self.views.lock().unwrap().clone().unwrap(),
                installs: Arc::clone(&self.installs),
            }))
        }
    }

    fn updates(answers: Vec<Answer>, failure: Option<Failure>) -> Arc<Updates<FakeSource>> {
        let updates = Arc::new(Updates::new(
            Some(FakeSource {
                answers: Mutex::new(answers),
                checks: Arc::default(),
                failure,
                seen: Arc::default(),
                views: Mutex::default(),
                installs: Arc::default(),
            }),
            None,
        ));
        let source = updates.source.as_ref().unwrap();
        *source.views.lock().unwrap() = Some(updates.views());
        updates
    }

    fn offline() -> Answer {
        Err("offline".to_owned())
    }

    fn available(version: &str) -> UpdateStatus {
        UpdateStatus::Available {
            version: version.to_owned(),
        }
    }

    async fn check_times(answers: Vec<Answer>, hours: u64) -> Vec<u64> {
        let updates = updates(answers, None);
        let start = Instant::now();
        let running = timeout(Duration::from_secs(hours * 60 * 60), updates.run());
        assert!(running.await.is_err());
        let checks = updates.source.as_ref().unwrap().checks.lock().unwrap();
        checks
            .iter()
            .map(|check| (*check - start).as_secs() / 60)
            .collect()
    }

    #[tokio::test(start_paused = true)]
    async fn looks_at_the_start_and_every_six_hours() {
        let times = check_times(vec![Ok(None)], 13).await;
        assert_eq!([0, 360, 720], *times);
    }

    #[tokio::test(start_paused = true)]
    async fn tries_again_soon_when_github_cannot_be_reached() {
        let times = check_times(vec![offline(), offline(), Ok(None)], 5).await;
        assert_eq!([0, 15, 30], *times);
    }

    #[tokio::test(start_paused = true)]
    async fn a_check_ends_up_to_date_available_or_not_checked() {
        for (answer, status) in [
            (Ok(None), UpdateStatus::UpToDate),
            (Ok(Some("2.1.0")), available("2.1.0")),
            (offline(), UpdateStatus::NotChecked),
        ] {
            let checked = answer.is_ok();
            let updates = updates(vec![answer], None);
            assert_eq!(UpdateStatus::Checking, updates.view().status);
            assert_eq!(checked, updates.check().await);
            assert_eq!(status, updates.view().status);
            assert_eq!(checked, updates.view().last_check.is_some());
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_found_update_stays_while_later_checks_run_or_fail() {
        let updates = updates(
            vec![Ok(Some("2.1.0")), offline(), Ok(Some("2.2.0")), Ok(None)],
            None,
        );
        updates.check().await;
        let mut views = updates.views();
        updates.check().await;
        assert_eq!(available("2.1.0"), updates.view().status);
        assert!(!views.has_changed().unwrap());
        updates.check().await;
        assert_eq!(available("2.2.0"), views.borrow_and_update().status);
        updates.check().await;
        assert_eq!(UpdateStatus::UpToDate, updates.view().status);
    }

    #[tokio::test(start_paused = true)]
    async fn installing_shows_the_progress() {
        let updates = updates(vec![Ok(Some("2.1.0"))], None);
        updates.check().await;
        updates.install().await;
        let seen = updates.source.as_ref().unwrap().seen.lock().unwrap();
        assert_eq!(
            [Some(0), Some(40), Some(100)].map(|percent| UpdateStatus::Downloading {
                version: "2.1.0".to_owned(),
                percent,
            }),
            **seen
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_failed_update_can_be_tried_again() {
        let failure = Failure {
            reason: Reason::WrongSignature,
            detail: "wrong key".to_owned(),
        };
        let updates = updates(vec![Ok(Some("2.1.0"))], Some(failure));
        updates.check().await;
        for attempt in 1..=2 {
            updates.install().await;
            assert_eq!(
                UpdateStatus::Failed {
                    version: "2.1.0".to_owned(),
                    reason: Reason::WrongSignature,
                },
                updates.view().status
            );
            let installs = &updates.source.as_ref().unwrap().installs;
            assert_eq!(attempt, installs.load(Ordering::SeqCst));
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_second_click_and_a_check_wait_for_the_running_install() {
        let updates = updates(vec![Ok(Some("2.1.0"))], None);
        updates.check().await;
        let installing = tokio::spawn({
            let updates = Arc::clone(&updates);
            async move { updates.install().await }
        });
        sleep(Duration::from_millis(500)).await;
        updates.install().await;
        updates.check().await;
        let source = updates.source.as_ref().unwrap();
        assert_eq!(1, source.checks.lock().unwrap().len());
        installing.await.unwrap();
        assert_eq!(1, source.installs.load(Ordering::SeqCst));
    }

    #[tokio::test(start_paused = true)]
    async fn a_build_without_a_source_never_looks() {
        let updates = Updates::<FakeSource>::new(None, None);
        updates.run().await;
        updates.check().await;
        updates.install().await;
        assert_eq!(UpdateStatus::Off, updates.view().status);
    }
}
