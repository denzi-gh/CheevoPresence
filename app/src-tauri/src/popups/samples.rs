use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use cheevo_core::popup::{ChallengeState, Popup, Rank, Unlocked};
use serde::Deserialize;
use tauri::{AppHandle, Manager};

use super::Popups;
use super::overlay::Message;
use super::trackers;

const ID: u32 = 0;
const LEADERBOARD: &str = "Test Leaderboard Run";
const TRACK_EVERY: Duration = Duration::from_millis(100);
const ENEMIES: u32 = 10;
const DEFEATED: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sample {
    Hardcore,
    Softcore,
    Progress,
    Challenge,
    ChallengeEarned,
    ChallengeLost,
    ChallengeFailed,
    LeaderboardStarted,
    LeaderboardFailed,
    LeaderboardSubmitted,
    Tracker,
}

#[derive(Default)]
pub struct Samples {
    waiting: Mutex<Vec<Popup>>,
    // Odd while the tracker runs, so a new run also ends the thread of the last one.
    tracker: Arc<AtomicU32>,
    more_defeated: AtomicU32,
}

impl Samples {
    pub fn play(&self, app: &AppHandle, sample: Sample) -> bool {
        let tracking = sample == Sample::Tracker && self.toggle_tracker(app);
        let popups = self.popups(sample, tracking);
        self.waiting().extend(popups);
        tracking
    }

    pub fn are_waiting(&self) -> bool {
        !self.waiting().is_empty()
    }

    pub fn take(&self) -> Vec<Popup> {
        std::mem::take(&mut *self.waiting())
    }

    fn popups(&self, sample: Sample, tracking: bool) -> Vec<Popup> {
        match sample {
            Sample::Hardcore => vec![unlocked(true, 12_480)],
            Sample::Softcore => vec![unlocked(false, 1_935)],
            Sample::Progress => self.defeat_enemy(),
            Sample::Challenge => vec![challenge(ChallengeState::Active)],
            Sample::ChallengeEarned => {
                vec![challenge(ChallengeState::Earned), unlocked(true, 12_480)]
            }
            Sample::ChallengeLost => vec![challenge(ChallengeState::Failed), challenge_failed()],
            Sample::ChallengeFailed => vec![challenge_failed()],
            Sample::LeaderboardStarted => vec![Popup::LeaderboardStarted {
                id: 1,
                title: LEADERBOARD.to_owned(),
                text: "Finish the level as fast as you can".to_owned(),
            }],
            Sample::LeaderboardFailed => vec![Popup::LeaderboardFailed {
                id: 2,
                title: LEADERBOARD.to_owned(),
            }],
            Sample::LeaderboardSubmitted => vec![Popup::LeaderboardSubmitted {
                id: 3,
                title: LEADERBOARD.to_owned(),
                score: "1:23.45".to_owned(),
                rank: Some(Rank {
                    before: Some(57),
                    now: 42,
                    entries: 1_204,
                }),
            }],
            Sample::Tracker => vec![Popup::Tracker {
                id: ID,
                display: tracking.then(|| trackers::display(Duration::ZERO)),
            }],
        }
    }

    fn defeat_enemy(&self) -> Vec<Popup> {
        let more = self.more_defeated.fetch_add(1, Ordering::Relaxed);
        let before = (DEFEATED + more) % ENEMIES;
        let now = before + 1;
        let mut popups = vec![Popup::Progress {
            id: ID,
            task: format!("Defeat {ENEMIES} enemies"),
            badge: None,
            before,
            now,
            target: ENEMIES,
        }];
        if now == ENEMIES {
            popups.push(unlocked(true, 12_480));
        }
        popups
    }

    fn toggle_tracker(&self, app: &AppHandle) -> bool {
        let run = self.tracker.fetch_add(1, Ordering::Relaxed) + 1;
        let running = run % 2 == 1;
        if running {
            let app = app.clone();
            let tracker = self.tracker.clone();
            thread::spawn(move || {
                let start = Instant::now();
                while tracker.load(Ordering::Relaxed) == run {
                    let display = trackers::display(start.elapsed());
                    let message = Message::Track {
                        id: ID,
                        display: Some(display),
                    };
                    app.state::<Popups>().overlay.send(&app, message);
                    thread::sleep(TRACK_EVERY);
                }
            });
        }
        running
    }

    fn waiting(&self) -> MutexGuard<'_, Vec<Popup>> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn challenge(state: ChallengeState) -> Popup {
    Popup::Challenge {
        id: ID,
        badge: None,
        state,
    }
}

fn challenge_failed() -> Popup {
    Popup::ChallengeFailed {
        title: "Test Challenge".to_owned(),
        text: "Beat the level without taking damage".to_owned(),
        badge: None,
    }
}

fn unlocked(hardcore: bool, score: u32) -> Popup {
    Popup::Unlocked(Unlocked {
        title: "Test Achievement Unlock".to_owned(),
        text: "25 point unlock test yippie".to_owned(),
        hardcore,
        badge: None,
        points: 25,
        score: Some(score),
    })
}
