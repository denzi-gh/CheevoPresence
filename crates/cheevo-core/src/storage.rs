use std::ffi::OsString;
use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::Value;
use tracing::Level;

use crate::config::Config;
use crate::log::Area;
use crate::log_event;
use crate::state::AppState;

pub const APP_NAME: &str = "CheevoPresence";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum System {
    Windows,
    Mac,
    Linux,
}

impl System {
    pub const CURRENT: Self = if cfg!(windows) {
        Self::Windows
    } else if cfg!(target_os = "macos") {
        Self::Mac
    } else {
        Self::Linux
    };
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppPaths {
    pub config_dir: PathBuf,
    pub log_dir: PathBuf,
}

impl AppPaths {
    pub fn for_app(name: &str) -> Option<Self> {
        Self::resolve(System::CURRENT, name, |key| std::env::var_os(key))
    }

    pub fn resolve(
        system: System,
        name: &str,
        env: impl Fn(&str) -> Option<OsString>,
    ) -> Option<Self> {
        let dir = |key: &str| {
            env(key)
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
        };
        let xdg = |key: &str, fallback: &str| {
            let home = dir("HOME");
            dir(key)
                .and_then(|path| match path.strip_prefix("~") {
                    Ok(rest) => home.as_ref().map(|home| home.join(rest)),
                    Err(_) => Some(path),
                })
                .filter(|path| path.is_absolute())
                .or_else(|| home.as_ref().map(|home| home.join(fallback)))
        };
        let (config_dir, log_dir) = match system {
            System::Windows => {
                let config_dir = dir("APPDATA")?.join(name);
                (config_dir.clone(), config_dir.join("logs"))
            }
            System::Mac => {
                let config_dir = dir("HOME")?.join("Library/Application Support").join(name);
                (config_dir.clone(), config_dir.join("logs"))
            }
            System::Linux => (
                xdg("XDG_CONFIG_HOME", ".config")?.join(name),
                xdg("XDG_STATE_HOME", ".local/state")?
                    .join(name)
                    .join("logs"),
            ),
        };
        Some(Self {
            config_dir,
            log_dir,
        })
    }

    pub fn config_file(&self) -> PathBuf {
        self.config_dir.join("config.json")
    }

    pub fn backup_file(&self) -> PathBuf {
        self.config_dir.join("config.backup.json")
    }

    pub fn broken_file(&self) -> PathBuf {
        self.config_dir.join("config.broken.json")
    }

    pub fn state_file(&self) -> PathBuf {
        self.config_dir.join("state.json")
    }

    pub fn emulators_file(&self) -> PathBuf {
        self.config_dir.join("emulators.json")
    }

    pub fn key_file(&self) -> PathBuf {
        self.config_dir.join("api-key")
    }

    pub fn log_file(&self) -> PathBuf {
        self.log_dir.join("cheevo.log")
    }
}

pub fn save_config(paths: &AppPaths, config: &Config) -> io::Result<()> {
    let path = paths.config_file();
    write_json(&path, config).inspect_err(|error| {
        log_event!(
            Level::WARN,
            Area::Config,
            "save_failed",
            path = path.as_path(),
            error_type = error.kind().to_string(),
        );
    })?;
    log_event!(Level::INFO, Area::Config, "save", path = path.as_path());
    Ok(())
}

pub fn load_state(paths: &AppPaths) -> AppState {
    read_json(&paths.state_file())
        .ok()
        .flatten()
        .and_then(|raw| serde_json::from_value(raw).ok())
        .unwrap_or_default()
}

pub fn save_state(paths: &AppPaths, state: &AppState) -> io::Result<()> {
    write_json(&paths.state_file(), state)
}

pub(crate) fn read_json(path: &Path) -> io::Result<Option<Value>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

pub(crate) fn write_json(path: &Path, value: &impl Serialize) -> io::Result<()> {
    write_private(path, &serde_json::to_vec_pretty(value)?)
}

pub(crate) fn write_private(path: &Path, contents: &[u8]) -> io::Result<()> {
    let dir = path.parent().ok_or(ErrorKind::InvalidInput)?;
    fs::create_dir_all(dir)?;
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    file.write_all(contents)?;
    file.as_file().sync_all()?;
    file.persist(path)?;
    Ok(())
}
