use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use cheevo_core::popup::Popup;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use super::platform::{self, Area};

const LABEL: &str = "overlay";
const EVENT: &str = "overlay";
const WIDTH: f64 = 800.0;
const HEIGHT: f64 = 620.0;
const FULL_SIZE_AT: f64 = 980.0;
const RAISE_EVERY: Duration = Duration::from_secs(1);

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Message {
    Prepare {
        badges: Vec<Option<String>>,
    },
    Show {
        popup: Box<Popup>,
        volume: u8,
        scale: f64,
    },
}

#[derive(Default)]
struct State {
    ready: bool,
    waiting: Vec<Message>,
    shown: u32,
    finished: u32,
    placed: Option<(Area, Instant)>,
}

#[derive(Default)]
pub struct Overlay(Mutex<State>);

impl Overlay {
    pub fn open(&self, app: &AppHandle, area: Area) -> tauri::Result<()> {
        let window = match app.get_webview_window(LABEL) {
            Some(window) => window,
            None => {
                *self.state() = State::default();
                create(app)?
            }
        };
        let corner = corner(area);
        let mut state = self.state();
        let settled = state
            .placed
            .is_some_and(|(placed, at)| placed == corner && at.elapsed() < RAISE_EVERY);
        if !settled {
            state.placed = Some((corner, Instant::now()));
            drop(state);
            platform::raise(&window, corner);
        }
        Ok(())
    }

    pub fn close(&self, app: &AppHandle) {
        if let Some(window) = app.get_webview_window(LABEL) {
            let _ = window.destroy();
        }
        *self.state() = State::default();
    }

    pub fn send(&self, app: &AppHandle, message: Message) {
        let mut state = self.state();
        state.shown += u32::from(matches!(message, Message::Show { .. }));
        if state.ready {
            let _ = app.emit_to(LABEL, EVENT, message);
        } else {
            state.waiting.push(message);
        }
    }

    pub fn ready(&self, app: &AppHandle) {
        let mut state = self.state();
        state.ready = true;
        for message in std::mem::take(&mut state.waiting) {
            let _ = app.emit_to(LABEL, EVENT, message);
        }
    }

    pub fn finished(&self, shown: u32) {
        self.state().finished = shown;
    }

    pub fn is_playing(&self) -> bool {
        let state = self.state();
        state.shown != state.finished
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub fn scale(area: Area) -> f64 {
    (f64::from(area.height) / FULL_SIZE_AT).clamp(0.6, 3.0)
}

fn corner(area: Area) -> Area {
    let scale = scale(area);
    let width = area.width.min((WIDTH * scale) as i32);
    let height = area.height.min((HEIGHT * scale) as i32);
    Area {
        x: area.x + area.width - width,
        y: area.y + area.height - height,
        width,
        height,
    }
}

fn create(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    let builder = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("overlay.html".into()))
        .title("CheevoPresence")
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .focused(false)
        .focusable(false);
    #[cfg(not(target_os = "macos"))]
    let builder = builder.transparent(true);
    let window = builder.build()?;
    window.set_ignore_cursor_events(true)?;
    Ok(window)
}

#[cfg(test)]
mod tests {
    use super::{Area, corner, scale};

    fn area(width: i32, height: i32) -> Area {
        Area {
            x: 100,
            y: 50,
            width,
            height,
        }
    }

    #[test]
    fn the_overlay_sits_in_the_lower_right_corner_of_the_game() {
        let game = area(1920, 980);
        assert_eq!(
            corner(game),
            Area {
                x: 100 + 1920 - 800,
                y: 50 + 980 - 620,
                width: 800,
                height: 620
            }
        );
    }

    #[test]
    fn the_overlay_never_leaves_a_small_game_window() {
        let game = area(320, 240);
        assert_eq!(scale(game), 0.6);
        assert_eq!(corner(game), game);
    }
}
