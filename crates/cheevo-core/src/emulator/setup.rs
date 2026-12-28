use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use super::{Emulator, UserFolders};
use crate::storage::{AppPaths, read_json, write_json, write_private};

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

impl Emulator {
    pub fn is_set_up(self, program: &Path, folders: &UserFolders) -> bool {
        self.settings_folder(program, folders)
            .is_some_and(|folder| {
                self.wishes()
                    .iter()
                    .all(|(file, wanted)| has_all(&read(&folder.join(file)), wanted))
            })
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

    fn change(self, file: &Path, wanted: &[Wanted]) -> io::Result<()> {
        let old = match fs::read_to_string(file) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => String::new(),
            Err(error) => return Err(error),
        };
        if has_all(&old, wanted) {
            return Ok(());
        }
        if !old.is_empty() {
            let mut backup = OsString::from(file);
            backup.push(".cheevopresence-backup");
            fs::write(PathBuf::from(backup), &old)?;
        }
        let new = wanted.iter().fold(old, |text, &(section, key, value)| {
            with_value(&text, section, key, &self.line(key, value))
        });
        write_private(file, new.as_bytes())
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

fn has_all(text: &str, wanted: &[Wanted]) -> bool {
    wanted.iter().all(
        |&(section, key, wanted)| match (value(text, section, key), key) {
            (Some(value), "frontend_log_level") => value == "0" || value == "1",
            (Some(value), "Verbosity") => value == "4" || value == "5",
            (Some(value), _) => value.eq_ignore_ascii_case(wanted),
            (None, key) => key == "frontend_log_level",
        },
    )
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
    let end = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<&str> = text.lines().collect();
    let start = match section {
        None => Some(0),
        Some(_) => lines
            .iter()
            .position(|line| section_of(line) == section)
            .map(|at| at + 1),
    };
    let header = section.map(|name| format!("[{name}]"));
    match start {
        Some(start) => {
            let stop = lines[start..]
                .iter()
                .position(|line| section_of(line).is_some())
                .map_or(lines.len(), |length| start + length);
            match (start..stop).find(|&at| key_of(lines[at]) == Some(key)) {
                Some(at) => lines[at] = line,
                None => lines.insert(start, line),
            }
        }
        None => {
            lines.extend(header.as_deref());
            lines.push(line);
        }
    }
    let mut text = lines.join(end);
    text.push_str(end);
    text
}
