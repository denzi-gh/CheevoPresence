use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::io::{self, ErrorKind};
use std::ops::Range;
use std::path::{Path, PathBuf};

use serde::Serialize;

use super::{Emulator, UserFolders};
use crate::storage::{AppPaths, read_json, write_json, write_private};

const BACKUP: &str = ".cheevopresence-backup";

type Wanted = (Option<&'static str>, &'static str, &'static str);

type Wishes = (&'static str, &'static [Wanted]);

const RETROARCH: [Wishes; 1] = [(
    "retroarch.cfg",
    &[
        (None, "log_verbosity", "true"),
        (None, "log_to_file", "true"),
        (None, "frontend_log_level", "1"),
    ],
)];
const DOLPHIN: [Wishes; 2] = [
    (
        "Logger.ini",
        &[
            (Some("Options"), "WriteToFile", "True"),
            (Some("Options"), "Verbosity", "4"),
            (Some("Logs"), "RetroAchievements", "True"),
        ],
    ),
    (
        "GFX.ini",
        &[(Some("Settings"), "LogRenderTimeToFile", "True")],
    ),
];

pub type Programs = BTreeMap<Emulator, PathBuf>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SetupFile {
    pub name: &'static str,
    pub path: Option<String>,
    pub changes: Vec<SetupChange>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SetupChange {
    pub section: Option<&'static str>,
    pub key: &'static str,
    pub old: Option<String>,
    pub new: &'static str,
    pub is_done: bool,
    pub before: Option<String>,
    pub can_revert: bool,
}

impl Emulator {
    pub fn is_set_up(self, program: &Path, folders: &UserFolders) -> bool {
        self.settings_folder(program, folders)
            .is_some_and(|folder| {
                self.wishes()
                    .iter()
                    .all(|(file, wanted)| has_all(&read(&folder.join(file)), wanted))
            })
    }

    pub fn setup_files(self, program: Option<&Path>, folders: &UserFolders) -> Vec<SetupFile> {
        let folder = program.and_then(|program| self.settings_folder(program, folders));
        self.wishes()
            .iter()
            .map(|&(name, wanted)| {
                let path = folder.as_ref().map(|folder| folder.join(name));
                let text = path.as_deref().map(read);
                let backup = path.as_deref().and_then(read_backup);
                let value_in = |text: &Option<String>, wish: &Wanted| {
                    value(text.as_deref()?, wish.0, wish.1).map(str::to_owned)
                };
                let change = |wish: &Wanted| SetupChange {
                    section: wish.0,
                    key: wish.1,
                    old: value_in(&text, wish),
                    new: wish.2,
                    is_done: text.as_deref().is_some_and(|text| has(text, wish)),
                    before: value_in(&backup, wish),
                    can_revert: text
                        .as_deref()
                        .zip(backup.as_deref())
                        .is_some_and(|(text, backup)| is_changed(text, backup, wish)),
                };
                SetupFile {
                    name,
                    path: path.map(|path| path.display().to_string()),
                    changes: wanted.iter().map(change).collect(),
                }
            })
            .collect()
    }

    pub fn pauses_in_background(self, program: &Path, folders: &UserFolders) -> bool {
        self == Self::RetroArch
            && self.settings_folder(program, folders).is_none_or(|folder| {
                let text = read(&folder.join("retroarch.cfg"));
                value(&text, None, "pause_nonactive") != Some("false")
            })
    }

    pub fn set_up(self, program: &Path, folders: &UserFolders) -> io::Result<()> {
        let folder = self
            .settings_folder(program, folders)
            .ok_or(ErrorKind::NotFound)?;
        self.wishes()
            .iter()
            .try_for_each(|(file, wanted)| self.change(&folder.join(file), wanted))
    }

    pub fn revert(self, program: &Path, folders: &UserFolders) -> io::Result<()> {
        let folder = self
            .settings_folder(program, folders)
            .ok_or(ErrorKind::NotFound)?;
        self.wishes()
            .iter()
            .try_for_each(|(file, wanted)| self.change_back(&folder.join(file), wanted))
    }

    fn change(self, file: &Path, wanted: &[Wanted]) -> io::Result<()> {
        let old = match fs::read_to_string(file) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => String::new(),
            Err(error) => return Err(error),
        };
        if has_all(&old, wanted) {
            return Ok(());
        }
        let keeps_backup = read_backup(file)
            .is_some_and(|backup| wanted.iter().any(|wish| is_changed(&old, &backup, wish)));
        if !keeps_backup {
            fs::write(backup_of(file), &old)?;
        }
        let missing = wanted.iter().filter(|wish| !has(&old, wish));
        let new = missing.fold(old.clone(), |text, &(section, key, value)| {
            with_value(&text, section, key, &self.line(key, value))
        });
        write_private(file, new.as_bytes())
    }

    fn change_back(self, file: &Path, wanted: &[Wanted]) -> io::Result<()> {
        let Some(backup) = read_backup(file) else {
            return Ok(());
        };
        let text = fs::read_to_string(file)?;
        let changed = wanted
            .iter()
            .filter(|wish| is_changed(&text, &backup, wish));
        let old = changed.fold(text.clone(), |text, &(section, key, _)| {
            match value(&backup, section, key) {
                Some(value) => with_value(&text, section, key, &self.line(key, value)),
                None => without_value(&text, section, key),
            }
        });
        write_private(file, old.as_bytes())?;
        fs::remove_file(backup_of(file))
    }

    fn wishes(self) -> &'static [Wishes] {
        match self {
            Self::RetroArch => &RETROARCH,
            Self::Dolphin => &DOLPHIN,
            Self::RALibretro => &[],
        }
    }

    fn line(self, key: &str, value: &str) -> String {
        match self {
            Self::RetroArch => format!("{key} = \"{value}\""),
            Self::Dolphin | Self::RALibretro => format!("{key} = {value}"),
        }
    }
}

pub fn load_programs(paths: &AppPaths) -> Programs {
    read_json(&paths.emulators_file())
        .ok()
        .flatten()
        .and_then(|raw| serde_json::from_value(raw).ok())
        .unwrap_or_default()
}

pub fn save_programs(paths: &AppPaths, programs: &Programs) -> io::Result<()> {
    write_json(&paths.emulators_file(), programs)
}

fn read(file: &Path) -> String {
    let text = fs::read(file).unwrap_or_default();
    String::from_utf8_lossy(&text).into_owned()
}

fn backup_of(file: &Path) -> PathBuf {
    let mut backup = OsString::from(file);
    backup.push(BACKUP);
    backup.into()
}

fn read_backup(file: &Path) -> Option<String> {
    fs::read_to_string(backup_of(file)).ok()
}

fn is_changed(text: &str, backup: &str, wish: &Wanted) -> bool {
    has(text, wish) && !has(backup, wish)
}

fn has_all(text: &str, wanted: &[Wanted]) -> bool {
    wanted.iter().all(|wish| has(text, wish))
}

fn has(text: &str, &(section, key, wanted): &Wanted) -> bool {
    match (value(text, section, key), key) {
        (Some(value), "frontend_log_level") => value == "0" || value == "1",
        (Some(value), "Verbosity") => value == "4" || value == "5",
        (Some(value), _) => value.eq_ignore_ascii_case(wanted),
        (None, key) => key == "frontend_log_level",
    }
}

fn section_of(line: &str) -> Option<&str> {
    line.trim().strip_prefix('[')?.strip_suffix(']')
}

fn key_of(line: &str) -> Option<&str> {
    line.split_once('=').map(|(key, _)| key.trim())
}

fn value<'a>(text: &'a str, section: Option<&str>, key: &str) -> Option<&'a str> {
    let mut current = None;
    text.lines().find_map(|line| {
        if let Some(name) = section_of(line) {
            current = Some(name);
        }
        let found = current == section && key_of(line) == Some(key);
        let (_, value) = line.split_once('=').filter(|_| found)?;
        Some(value.trim().trim_matches('"'))
    })
}

fn with_value(text: &str, section: Option<&str>, key: &str, line: &str) -> String {
    let mut lines: Vec<&str> = text.lines().collect();
    let header = section.map(|name| format!("[{name}]"));
    match section_lines(&lines, section) {
        Some(range) => match range.clone().find(|&at| key_of(lines[at]) == Some(key)) {
            Some(at) => lines[at] = line,
            None => lines.insert(range.start, line),
        },
        None => {
            lines.extend(header.as_deref());
            lines.push(line);
        }
    }
    joined(&lines, text)
}

fn without_value(text: &str, section: Option<&str>, key: &str) -> String {
    let mut lines: Vec<&str> = text.lines().collect();
    let found = section_lines(&lines, section)
        .and_then(|mut range| range.find(|&at| key_of(lines[at]) == Some(key)));
    if let Some(at) = found {
        lines.remove(at);
    }
    joined(&lines, text)
}

fn section_lines(lines: &[&str], section: Option<&str>) -> Option<Range<usize>> {
    let start = match section {
        None => 0,
        Some(_) => lines.iter().position(|line| section_of(line) == section)? + 1,
    };
    let stop = lines[start..]
        .iter()
        .position(|line| section_of(line).is_some())
        .map_or(lines.len(), |length| start + length);
    Some(start..stop)
}

fn joined(lines: &[&str], text: &str) -> String {
    let end = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut joined = lines.join(end);
    joined.push_str(end);
    joined
}
