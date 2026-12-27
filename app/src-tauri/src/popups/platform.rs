use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameWindow {
    pub program: PathBuf,
    pub area: Area,
    pub is_active: bool,
}

#[cfg(windows)]
pub use super::windows::{desktop, find_game, open_programs, raise};

#[cfg(not(windows))]
mod unsupported {
    use std::path::PathBuf;

    use super::{Area, GameWindow};

    pub fn open_programs() -> Vec<PathBuf> {
        Vec::new()
    }

    pub fn find_game() -> Option<GameWindow> {
        None
    }

    pub fn desktop() -> Option<Area> {
        None
    }

    pub fn raise(_: &tauri::WebviewWindow, _: Area) {}
}

#[cfg(not(windows))]
pub use unsupported::{desktop, find_game, open_programs, raise};
