mod leaderboards;
mod overlay;
mod platform;
mod samples;
mod setup;
mod trackers;
#[cfg(windows)]
mod windows;

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use cheevo_core::emulator::{Emulator, Event, Frames, Programs, UserFolders, Watcher};
use cheevo_core::leaderboards::Leaderboard;
use cheevo_core::log::Area as LogArea;
use cheevo_core::log::tracing::Level;
use cheevo_core::log_event;
use cheevo_core::popup::{Board, Popup, Rank};
use cheevo_core::ra::RaClient;
use tauri::{AppHandle, Manager};

use crate::AppRuntime;
pub use samples::Sample;
pub use setup::{EmulatorView, SetupError};

use leaderboards::Leaderboards;
use overlay::{Message, Overlay};
use platform::{Area, GameWindow};
use samples::Samples;
use trackers::Trackers;

const TICK: Duration = Duration::from_millis(100);
const FIND_LOG_EVERY: Duration = Duration::from_secs(2);
const RETRY_BOARD_AFTER: Duration = Duration::from_secs(60);

pub struct Popups {
    api: RaClient,
    overlay: Overlay,
    samples: Samples,
    programs: Mutex<Option<Programs>>,
}

impl Popups {
    pub fn new(api: RaClient) -> Self {
        Self {
            api,
            overlay: Overlay::default(),
            samples: Samples::default(),
            programs: Mutex::default(),
        }
    }

    pub fn ready(&self, app: &AppHandle) {
        self.overlay.ready(app);
    }

    pub fn finished(&self, shown: u32) {
        self.overlay.finished(shown);
    }

    pub fn test(&self, app: &AppHandle, sample: Sample) -> bool {
        self.samples.play(app, sample)
    }

    fn show_samples(&self, app: &AppHandle, game: Option<Area>) {
        for popup in self.samples.take() {
            if let Some(area) = game.or_else(platform::desktop) {
                self.show(app, area, popup);
            }
        }
    }

    fn show_wanted(&self, app: &AppHandle, area: Area, popup: Popup) {
        let configs = app.state::<AppRuntime>().configs();
        let is_wanted = configs.borrow().shows(&popup);
        if is_wanted {
            self.show(app, area, popup);
        }
    }

    fn track(&self, app: &AppHandle, id: u32, display: Option<String>) {
        self.overlay.send(app, Message::Track { id, display });
    }

    fn show(&self, app: &AppHandle, area: Area, popup: Popup) {
        let (corner, sound, volume) = {
            let configs = app.state::<AppRuntime>().configs();
            let config = configs.borrow();
            (config.popup_corner, config.popup_sound, config.popup_volume)
        };
        if let Err(error) = self.overlay.open(app, area, corner) {
            log_event!(
                Level::WARN,
                LogArea::Popup,
                "overlay_failed",
                detail = error.to_string(),
            );
            return;
        }
        let message = Message::Show {
            popup: Box::new(popup),
            sound,
            volume,
            scale: overlay::scale(area),
            corner,
        };
        self.overlay.send(app, message);
    }
}

pub fn start(app: AppHandle) {
    if !cfg!(windows) {
        return;
    }
    let (ranked, submitted) = mpsc::channel();
    let mut feed = Feed {
        folders: setup::folders(&app),
        app,
        program: None,
        watcher: None,
        looked_for_log: None,
        game: None,
        ranked,
        submitted,
        trackers: Trackers::default(),
        waits_in_background: false,
        frames: None,
        ticked: Instant::now(),
    };
    thread::spawn(move || {
        loop {
            feed.tick();
            thread::sleep(TICK);
        }
    });
}

struct Feed {
    app: AppHandle,
    folders: UserFolders,
    program: Option<PathBuf>,
    watcher: Option<Watcher>,
    looked_for_log: Option<Instant>,
    game: Option<Game>,
    ranked: Sender<Submission>,
    submitted: Receiver<Submission>,
    trackers: Trackers,
    waits_in_background: bool,
    frames: Option<Frames>,
    ticked: Instant,
}

struct Submission {
    game_id: Option<u32>,
    id: u32,
    title: String,
    score: String,
    rank: Option<Rank>,
    tracker: Option<u32>,
}

type Loading = Receiver<Option<(Board, Leaderboards)>>;

struct Game {
    id: u32,
    board: Board,
    leaderboards: Leaderboards,
    loading: Option<Loading>,
    retry_at: Option<Instant>,
}

impl Feed {
    fn tick(&mut self) {
        let app = self.app.clone();
        let popups = app.state::<Popups>();
        let passed = self.ticked.elapsed();
        self.ticked = Instant::now();
        let (enabled, corner, tracks) = {
            let configs = app.state::<AppRuntime>().configs();
            let config = configs.borrow();
            (
                config.show_popups,
                config.popup_corner,
                config.show_popup_tracker,
            )
        };
        let window = if enabled || popups.samples.are_waiting() {
            platform::find_game()
        } else {
            None
        };
        popups.show_samples(&app, window.as_ref().map(|window| window.area));
        let Some(window) = window.filter(|_| enabled) else {
            self.leave(&popups);
            if !popups.overlay.is_playing() {
                popups.overlay.close(&app);
            }
            return;
        };
        if let Err(error) = popups.overlay.open(&app, window.area, corner) {
            log_event!(
                Level::DEBUG,
                LogArea::Popup,
                "overlay_failed",
                detail = error.to_string(),
            );
        }
        if !tracks {
            self.clear_trackers(&popups);
        }
        self.show_submitted(&popups, window.area);
        let waits = self.waits_in_background && !window.is_active;
        let passed = match self.frames.as_mut().and_then(Frames::passed) {
            Some(in_game) => in_game,
            None if waits => Duration::ZERO,
            None => passed,
        };
        for (id, time) in self.trackers.advance(passed) {
            popups.track(&app, id, Some(time));
        }
        self.follow_log(&popups, &window);
        self.follow_game(&popups);
        if self
            .game
            .as_ref()
            .is_some_and(|game| game.loading.is_some())
        {
            return;
        }
        let Some(watcher) = &mut self.watcher else {
            return;
        };
        for event in watcher.poll().unwrap_or_default() {
            self.handle(event, &popups, window.area, tracks);
        }
    }

    fn leave(&mut self, popups: &Popups) {
        self.program = None;
        self.watcher = None;
        self.frames = None;
        self.looked_for_log = None;
        self.game = None;
        self.submitted.try_iter().for_each(drop);
        self.clear_trackers(popups);
    }

    fn clear_trackers(&mut self, popups: &Popups) {
        for id in self.trackers.clear() {
            popups.track(&self.app, id, None);
        }
    }

    fn end_tracker(&mut self, popups: &Popups, leaderboard: u32) {
        if let Some(tracker) = self.trackers.stop(leaderboard) {
            self.hide_tracker(popups, tracker);
        }
    }

    fn hide_tracker(&mut self, popups: &Popups, id: u32) {
        self.trackers.remove(id);
        popups.track(&self.app, id, None);
    }

    fn follow_log(&mut self, popups: &Popups, window: &GameWindow) {
        if self.program.as_ref() != Some(&window.program) {
            self.leave(popups);
            self.program = Some(window.program.clone());
            popups.remember(&self.app, std::slice::from_ref(&window.program));
        }
        if self
            .looked_for_log
            .is_some_and(|at| at.elapsed() < FIND_LOG_EVERY)
        {
            return;
        }
        self.looked_for_log = Some(Instant::now());
        let name = window.program.file_name().and_then(|name| name.to_str());
        let Some(emulator) = name.and_then(Emulator::from_program) else {
            return;
        };
        let Some(path) = emulator.log_file(&window.program, &self.folders) else {
            return;
        };
        if self
            .watcher
            .as_ref()
            .is_some_and(|watcher| watcher.path() == path)
        {
            return;
        }
        if let Ok(watcher) = Watcher::attach(emulator, path) {
            log_event!(
                Level::INFO,
                LogArea::Popup,
                "log_found",
                emulator = format!("{emulator:?}"),
                path = watcher.path(),
            );
            self.frames = Frames::attach(emulator, watcher.path());
            self.waits_in_background =
                emulator.pauses_in_background(&window.program, &self.folders);
            self.watcher = Some(watcher);
        }
    }

    fn follow_game(&mut self, popups: &Popups) {
        let current = self
            .watcher
            .as_ref()
            .and_then(|watcher| watcher.session().game_id);
        if current != self.game.as_ref().map(|game| game.id) {
            self.game = current.map(|id| Game {
                id,
                board: Board::default(),
                leaderboards: Leaderboards::new(),
                loading: load_board(&self.app, popups.api.clone(), id),
                retry_at: Some(Instant::now() + RETRY_BOARD_AFTER),
            });
        }
        let Some(game) = &mut self.game else { return };
        if let Some(loading) = &game.loading {
            match loading.try_recv() {
                Err(TryRecvError::Empty) => return,
                Ok(Some((board, leaderboards))) => {
                    let badges = board.badges();
                    game.board = board;
                    game.leaderboards = leaderboards;
                    game.retry_at = None;
                    popups.overlay.send(&self.app, Message::Prepare { badges });
                }
                Ok(None) | Err(TryRecvError::Disconnected) => {
                    game.retry_at = Some(Instant::now() + RETRY_BOARD_AFTER);
                }
            }
            game.loading = None;
        } else if game.retry_at.is_some_and(|at| at <= Instant::now()) {
            game.retry_at = Some(Instant::now() + RETRY_BOARD_AFTER);
            game.loading = load_board(&self.app, popups.api.clone(), game.id);
        }
    }

    fn handle(&mut self, event: Event, popups: &Popups, area: Area, tracks: bool) {
        let hardcore = self
            .watcher
            .as_ref()
            .is_some_and(|watcher| watcher.session().hardcore);
        match event {
            Event::Unlocked { id, title } => {
                log_event!(
                    Level::INFO,
                    LogArea::Popup,
                    "unlocked",
                    achievement_id = id,
                    hardcore = hardcore,
                );
                let mut unknown = Board::default();
                let board = self
                    .game
                    .as_mut()
                    .map_or(&mut unknown, |game| &mut game.board);
                let popup = board.unlock(id, &title, hardcore);
                popups.show_wanted(&self.app, area, Popup::Unlocked(popup));
            }
            Event::Scored { total, .. } => {
                if let Some(game) = &mut self.game {
                    game.board.confirm_score(hardcore, total);
                }
            }
            Event::LeaderboardStarted { id, title } => {
                log_leaderboard("leaderboard_started", id);
                self.end_tracker(popups, id);
                let leaderboard = self.leaderboard(id).cloned().unwrap_or_default();
                if tracks
                    && leaderboard.is_race
                    && let Some(id) = self.trackers.start(id)
                {
                    let display = Some(trackers::display(Duration::ZERO));
                    popups.show_wanted(&self.app, area, Popup::Tracker { id, display });
                }
                let text = leaderboard.description;
                let popup = Popup::LeaderboardStarted { id, title, text };
                popups.show_wanted(&self.app, area, popup);
            }
            Event::LeaderboardFailed { id, title } => {
                log_leaderboard("leaderboard_failed", id);
                self.end_tracker(popups, id);
                popups.show_wanted(&self.app, area, Popup::LeaderboardFailed { id, title });
            }
            Event::LeaderboardSubmitted {
                id,
                title,
                score,
                value,
            } => {
                log_leaderboard("leaderboard_submitted", id);
                let tracker = self.trackers.stop(id);
                if let Some(tracker) = tracker {
                    popups.track(&self.app, tracker, Some(score.clone()));
                }
                let submission = Submission {
                    game_id: self.game.as_ref().map(|game| game.id),
                    id,
                    title,
                    score,
                    rank: None,
                    tracker,
                };
                self.submit(popups.api.clone(), submission, value);
            }
            Event::LeaderboardNotSent { id } => {
                log_leaderboard("leaderboard_not_sent", id);
                self.end_tracker(popups, id);
            }
            Event::GameLoaded { .. }
            | Event::GameClosed
            | Event::HardcoreChanged(_)
            | Event::Reset => self.clear_trackers(popups),
        }
    }

    fn leaderboard(&self, id: u32) -> Option<&Leaderboard> {
        self.game.as_ref()?.leaderboards.get(&id)
    }

    fn submit(&self, api: RaClient, mut submission: Submission, value: i64) {
        let id = submission.id;
        let before = self
            .leaderboard(id)
            .and_then(|leaderboard| leaderboard.rank);
        let user = self.app.state::<AppRuntime>().credentials();
        let ranked = self.ranked.clone();
        tauri::async_runtime::spawn(async move {
            if let (Some(user), Some(game_id)) = (&user, submission.game_id) {
                submission.rank =
                    leaderboards::rank_after(&api, user, game_id, id, value, before).await;
            }
            let _ = ranked.send(submission);
        });
    }

    fn show_submitted(&mut self, popups: &Popups, area: Area) {
        let submitted: Vec<_> = self.submitted.try_iter().collect();
        for Submission {
            game_id,
            id,
            title,
            score,
            rank,
            tracker,
        } in submitted
        {
            if let (Some(rank), Some(game)) = (rank, &mut self.game)
                && Some(game.id) == game_id
            {
                game.leaderboards.entry(id).or_default().rank = Some(rank.now);
            }
            if let Some(tracker) = tracker {
                self.hide_tracker(popups, tracker);
            }
            let popup = Popup::LeaderboardSubmitted {
                id,
                title,
                score,
                rank,
            };
            popups.show_wanted(&self.app, area, popup);
        }
    }
}

fn log_leaderboard(event: &'static str, id: u32) {
    log_event!(Level::INFO, LogArea::Popup, event, leaderboard_id = id);
}

fn load_board(app: &AppHandle, api: RaClient, game_id: u32) -> Option<Loading> {
    let user = app.state::<AppRuntime>().credentials()?;
    let (sender, receiver) = mpsc::channel();
    tauri::async_runtime::spawn(async move {
        let (info, points, leaderboards) = tokio::join!(
            api.game_info(&user, game_id),
            api.points(&user),
            leaderboards::load(&api, &user, game_id),
        );
        let board = match info {
            Ok(info) if !info.details.is_empty() => {
                Some((Board::new(info.details, points.ok()), leaderboards))
            }
            Ok(_) => None,
            Err(error) => {
                log_event!(
                    Level::WARN,
                    LogArea::Popup,
                    "set_not_loaded",
                    detail = error.to_string(),
                );
                None
            }
        };
        let _ = sender.send(board);
    });
    Some(receiver)
}
