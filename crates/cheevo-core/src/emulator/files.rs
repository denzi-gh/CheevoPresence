use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::Emulator;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UserFolders {
    pub documents: Option<PathBuf>,
    pub roaming: Option<PathBuf>,
}

impl Emulator {
    pub fn from_program(name: &str) -> Option<Self> {
        let name = name.to_ascii_lowercase();
        if name.starts_with("retroarch") {
            Some(Self::RetroArch)
        } else if name.starts_with("dolphin") {
            Some(Self::Dolphin)
        } else {
            None
        }
    }

    pub(super) fn settings_file(self, program: &Path, folders: &UserFolders) -> Option<PathBuf> {
        let home = program.parent()?;
        match self {
            Self::RetroArch => retroarch_settings(home, folders),
            Self::Dolphin => dolphin_settings(home, folders),
        }
    }

    pub fn log_file(self, program: &Path, folders: &UserFolders) -> Option<PathBuf> {
        let home = program.parent()?;
        match self {
            Self::RetroArch => retroarch_log(home, folders),
            Self::Dolphin => dolphin_log(home, folders),
        }
    }
}

fn retroarch_settings(home: &Path, folders: &UserFolders) -> Option<PathBuf> {
    [
        Some(home.to_owned()),
        in_folder(&folders.roaming, "RetroArch"),
    ]
    .into_iter()
    .flatten()
    .map(|folder| folder.join("retroarch.cfg"))
    .find(|file| file.exists())
}

fn retroarch_log(home: &Path, folders: &UserFolders) -> Option<PathBuf> {
    let config = retroarch_settings(home, folders)
        .and_then(|file| fs::read(file).ok())
        .unwrap_or_default();
    let folder = log_folder(&String::from_utf8_lossy(&config), home);
    let files = fs::read_dir(folder).ok()?;
    newest(files.filter_map(|file| {
        let path = file.ok()?.path();
        let name = path.file_name()?.to_str()?.to_ascii_lowercase();
        (name.starts_with("retroarch") && name.ends_with(".log")).then_some(path)
    }))
}

fn log_folder(config: &str, home: &Path) -> PathBuf {
    let value = config
        .lines()
        .filter_map(|line| line.split_once('='))
        .find(|(key, _)| key.trim() == "log_dir")
        .map_or("", |(_, value)| value.trim().trim_matches('"'));
    match value.strip_prefix(':') {
        Some(inside) => home.join(inside.trim_start_matches(['\\', '/'])),
        None if value.is_empty() || value == "default" => home.join("logs"),
        None => PathBuf::from(value),
    }
}

fn dolphin_users(home: &Path, folders: &UserFolders) -> Vec<PathBuf> {
    if home.join("portable.txt").exists() {
        return vec![home.join("User")];
    }
    [&folders.documents, &folders.roaming]
        .into_iter()
        .filter_map(|folder| in_folder(folder, "Dolphin Emulator"))
        .collect()
}

fn dolphin_settings(home: &Path, folders: &UserFolders) -> Option<PathBuf> {
    dolphin_users(home, folders)
        .into_iter()
        .find(|user| user.exists())
        .map(|user| user.join("Config").join("Logger.ini"))
}

fn dolphin_log(home: &Path, folders: &UserFolders) -> Option<PathBuf> {
    newest(
        dolphin_users(home, folders)
            .into_iter()
            .map(|user| user.join("Logs").join("dolphin.log")),
    )
}

fn in_folder(folder: &Option<PathBuf>, name: &str) -> Option<PathBuf> {
    folder.as_ref().map(|folder| folder.join(name))
}

fn newest(files: impl Iterator<Item = PathBuf>) -> Option<PathBuf> {
    files
        .filter_map(|path| {
            let changed = fs::metadata(&path).ok()?.modified().ok();
            Some((changed.unwrap_or(SystemTime::UNIX_EPOCH), path))
        })
        .max()
        .map(|(_, path)| path)
}
