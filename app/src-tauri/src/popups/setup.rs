use std::io;
use std::path::{Path, PathBuf};
use std::sync::PoisonError;

use cheevo_core::emulator::{Emulator, SetupFile, UserFolders, load_programs, save_programs};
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EmulatorView {
    emulator: Emulator,
    state: EmulatorState,
    is_open: bool,
    program: Option<String>,
    log: Option<String>,
    files: Vec<SetupFile>,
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
        [Emulator::RetroArch, Emulator::Dolphin, Emulator::RALibretro]
            .map(|emulator| {
                let program = self.program_of(app, emulator);
                let state = match &program {
                    None => EmulatorState::Unknown,
                    Some(program) if emulator.is_set_up(program, &folders) => EmulatorState::Ready,
                    Some(_) if is_open(&open, emulator) => EmulatorState::StillOpen,
                    Some(_) => EmulatorState::LogOff,
                };
                let log = program
                    .as_deref()
                    .and_then(|program| emulator.log_file(program, &folders));
                EmulatorView {
                    emulator,
                    state,
                    is_open: is_open(&open, emulator),
                    files: emulator.setup_files(program.as_deref(), &folders),
                    program: program.map(|program| program.display().to_string()),
                    log: log.map(|log| log.display().to_string()),
                }
            })
            .to_vec()
    }

    pub fn set_up(&self, app: &AppHandle, emulator: Emulator) -> Result<(), SetupError> {
        self.change(app, emulator, "emulator_set_up", Emulator::set_up)
    }

    pub fn revert(&self, app: &AppHandle, emulator: Emulator) -> Result<(), SetupError> {
        self.change(app, emulator, "emulator_reverted", Emulator::revert)
    }

    fn change(
        &self,
        app: &AppHandle,
        emulator: Emulator,
        event: &'static str,
        run: fn(Emulator, &Path, &UserFolders) -> io::Result<()>,
    ) -> Result<(), SetupError> {
        if is_open(&platform::open_programs(), emulator) {
            return Err(SetupError::EmulatorOpen);
        }
        let program = self
            .program_of(app, emulator)
            .ok_or(SetupError::EmulatorNotSetUp)?;
        run(emulator, &program, &folders(app)).map_err(|error| {
            log_event!(
                Level::WARN,
                LogArea::Popup,
                "emulator_not_changed",
                emulator = format!("{emulator:?}"),
                detail = error.to_string(),
            );
            SetupError::EmulatorNotSetUp
        })?;
        log_event!(
            Level::INFO,
            LogArea::Popup,
            event,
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

fn emulator_of(program: &Path) -> Option<Emulator> {
    Emulator::from_program(program.file_name()?.to_str()?)
}

fn is_open(programs: &[PathBuf], emulator: Emulator) -> bool {
    programs
        .iter()
        .any(|program| emulator_of(program) == Some(emulator))
}
