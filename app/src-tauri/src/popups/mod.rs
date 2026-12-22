mod overlay;
mod platform;
mod setup;
#[cfg(windows)]
mod windows;

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use cheevo_core::achievements::Rarity;
use cheevo_core::emulator::{Emulator, Event, Programs, UserFolders, Watcher};
use cheevo_core::log::Area as LogArea;
use cheevo_core::log::tracing::Level;
use cheevo_core::log_event;
use cheevo_core::popup::{Board, Popup};
use cheevo_core::ra::RaClient;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

use crate::AppRuntime;
pub use setup::{EmulatorView, SetupError};

use overlay::{Message, Overlay};
use platform::{Area, GameWindow};

const TICK: Duration = Duration::from_millis(100);
const FIND_LOG_EVERY: Duration = Duration::from_secs(2);
const RETRY_BOARD_AFTER: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sample {
    Common,
    Rare,
    VeryRare,
    Complete,
}

pub struct Popups {
    api: RaClient,
    overlay: Overlay,
    samples: Mutex<Vec<Sample>>,
    programs: Mutex<Option<Programs>>,
}

impl Popups {
    pub fn new(api: RaClient) -> Self {
        Self {
            api,
            overlay: Overlay::default(),
            samples: Mutex::default(),
            programs: Mutex::default(),
        }
    }

    pub fn ready(&self, app: &AppHandle) {
        self.overlay.ready(app);
    }

    pub fn finished(&self, shown: u32) {
        self.overlay.finished(shown);
    }

    pub fn test(&self, sample: Sample) {
        self.samples
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(sample);
    }

    fn has_samples(&self) -> bool {
        !self
            .samples
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_empty()
    }

    fn show_samples(&self, app: &AppHandle, game: Option<Area>) {
        let samples =
            std::mem::take(&mut *self.samples.lock().unwrap_or_else(PoisonError::into_inner));
        for sample in samples {
            if let Some(area) = game.or_else(platform::desktop) {
                let badges = app.state::<AppRuntime>().snapshot().badges;
                self.show(app, area, sample_popup(sample, &badges));
            }
        }
    }

    fn show(&self, app: &AppHandle, area: Area, popup: Popup) {
        let (corner, volume) = {
            let configs = app.state::<AppRuntime>().configs();
            let config = configs.borrow();
            (config.popup_corner, config.popup_volume)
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
    let mut feed = Feed {
        folders: setup::folders(&app),
        app,
        program: None,
        watcher: None,
        looked_for_log: None,
        game: None,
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
}

struct Game {
    id: u32,
    board: Board,
    loading: Option<Receiver<Option<Board>>>,
    retry_at: Option<Instant>,
}

impl Feed {
    fn tick(&mut self) {
        let app = self.app.clone();
        let popups = app.state::<Popups>();
        let (enabled, corner) = {
            let configs = app.state::<AppRuntime>().configs();
            let config = configs.borrow();
            (config.show_popups, config.popup_corner)
        };
        let window = if enabled || popups.has_samples() {
            platform::find_game()
        } else {
            None
        };
        popups.show_samples(&app, window.as_ref().map(|window| window.area));
        let Some(window) = window.filter(|_| enabled) else {
            self.leave();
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
            self.handle(event, &popups, window.area);
        }
    }

    fn leave(&mut self) {
        self.program = None;
        self.watcher = None;
        self.looked_for_log = None;
        self.game = None;
    }

    fn follow_log(&mut self, popups: &Popups, window: &GameWindow) {
        if self.program.as_ref() != Some(&window.program) {
            self.leave();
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
                loading: load_board(&self.app, popups.api.clone(), id),
                retry_at: Some(Instant::now() + RETRY_BOARD_AFTER),
            });
        }
        let Some(game) = &mut self.game else { return };
        if let Some(loading) = &game.loading {
            match loading.try_recv() {
                Err(TryRecvError::Empty) => return,
                Ok(Some(board)) => {
                    let badges = board.badges();
                    game.board = board;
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

    fn handle(&mut self, event: Event, popups: &Popups, area: Area) {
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
                popups.show(&self.app, area, popup);
            }
            Event::Scored { total, .. } => {
                if let Some(game) = &mut self.game {
                    game.board.confirm_score(hardcore, total);
                }
            }
            Event::GameLoaded { .. }
            | Event::GameClosed
            | Event::HardcoreChanged(_)
            | Event::Reset => {}
        }
    }
}

fn load_board(app: &AppHandle, api: RaClient, game_id: u32) -> Option<Receiver<Option<Board>>> {
    let user = app.state::<AppRuntime>().credentials()?;
    let (sender, receiver) = mpsc::channel();
    tauri::async_runtime::spawn(async move {
        let (info, points) = tokio::join!(api.game_info(&user, game_id), api.points(&user));
        let board = match info {
            Ok(info) if !info.details.is_empty() => Some(Board::new(info.details, points.ok())),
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

fn sample_popup(sample: Sample, badges: &[Option<String>]) -> Popup {
    let (title, rarity, percent, points) = match sample {
        Sample::Common => ("Key Moment", Rarity::Common, 61.3, 5),
        Sample::Rare => ("Cheers, Alchemist", Rarity::Rare, 8.4, 25),
        Sample::VeryRare => ("Who Needs Light", Rarity::VeryRare, 0.7, 50),
        Sample::Complete => ("The Last One", Rarity::Rare, 4.2, 25),
    };
    let mut set: Vec<_> = badges
        .iter()
        .map(|badge| badge.as_ref().map(|badge| format!("{badge}.png")))
        .collect();
    if set.is_empty() {
        set = vec![None; 59];
    }
    let total = u32::try_from(set.len()).unwrap_or(u32::MAX);
    let complete = sample == Sample::Complete;
    Popup {
        title: title.to_owned(),
        text: "This is a test".to_owned(),
        hardcore: true,
        rarity,
        percent: Some(percent),
        badge: set.first().cloned().flatten(),
        points,
        score: Some(12_480),
        earned: if complete { total - 1 } else { total / 2 },
        total,
        fresh: true,
        set: if complete { set } else { Vec::new() },
    }
}
