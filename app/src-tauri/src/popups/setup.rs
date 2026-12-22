use std::path::PathBuf;
use std::sync::PoisonError;

use cheevo_core::emulator::{Emulator, UserFolders, load_programs, save_programs};
use cheevo_core::log::Area as LogArea;
use cheevo_core::log::tracing::Level;
use cheevo_core::log_event;
use cheevo_core::storage::AppPaths;
use serde::Serialize;
use tauri::{AppHandle, Manager};

use super::{Popups, platform};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EmulatorState {
    Unknown,
    Ready,
    LogOff,
    StillOpen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct EmulatorView {
    emulator: Emulator,
    state: EmulatorState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SetupError {
    EmulatorOpen,
    EmulatorNotSetUp,
}

pub fn folders(app: &AppHandle) -> UserFolders {
    UserFolders {
        documents: app.path().document_dir().ok(),
        roaming: app.path().data_dir().ok(),
    }
}

impl Popups {
    pub fn emulators(&self, app: &AppHandle) -> Vec<EmulatorView> {
        let open = platform::open_programs();
        self.remember(app, &open);
        let folders = folders(app);
        [Emulator::RetroArch, Emulator::Dolphin]
            .map(|emulator| {
                let state = match self.program_of(app, emulator) {
                    None => EmulatorState::Unknown,
                    Some(program) if emulator.logs_unlocks(&program, &folders) => {
                        EmulatorState::Ready
                    }
                    Some(_) if is_open(&open, emulator) => EmulatorState::StillOpen,
                    Some(_) => EmulatorState::LogOff,
                };
                EmulatorView { emulator, state }
            })
            .to_vec()
    }

    pub fn set_up(&self, app: &AppHandle, emulator: Emulator) -> Result<(), SetupError> {
        if is_open(&platform::open_programs(), emulator) {
            return Err(SetupError::EmulatorOpen);
        }
        let program = self
            .program_of(app, emulator)
            .ok_or(SetupError::EmulatorNotSetUp)?;
        emulator
            .turn_on_log(&program, &folders(app))
            .map_err(|error| {
                log_event!(
                    Level::WARN,
                    LogArea::Popup,
                    "emulator_not_set_up",
                    emulator = format!("{emulator:?}"),
                    detail = error.to_string(),
                );
                SetupError::EmulatorNotSetUp
            })?;
        log_event!(
            Level::INFO,
            LogArea::Popup,
            "emulator_set_up",
            emulator = format!("{emulator:?}"),
        );
        Ok(())
    }

    pub fn remember(&self, app: &AppHandle, programs: &[PathBuf]) {
        let paths = app.state::<AppPaths>();
        let mut known = self.programs.lock().unwrap_or_else(PoisonError::into_inner);
        let known = known.get_or_insert_with(|| load_programs(&paths));
        let mut changed = false;
        for program in programs {
            if let Some(emulator) = emulator_of(program)
                && known.get(&emulator) != Some(program)
            {
                known.insert(emulator, program.clone());
                changed = true;
            }
        }
        if changed && let Err(error) = save_programs(&paths, known) {
            log_event!(
                Level::WARN,
                LogArea::Popup,
                "emulators_not_saved",
                detail = error.to_string(),
            );
        }
    }

    fn program_of(&self, app: &AppHandle, emulator: Emulator) -> Option<PathBuf> {
        self.remember(app, &[]);
        let known = self.programs.lock().unwrap_or_else(PoisonError::into_inner);
        let program = known.as_ref()?.get(&emulator)?;
        program.exists().then(|| program.clone())
    }
}

fn emulator_of(program: &std::path::Path) -> Option<Emulator> {
    Emulator::from_program(program.file_name()?.to_str()?)
}

fn is_open(programs: &[PathBuf], emulator: Emulator) -> bool {
    programs
        .iter()
        .any(|program| emulator_of(program) == Some(emulator))
}
