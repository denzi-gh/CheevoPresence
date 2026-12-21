use std::ffi::OsString;
use std::fs;
use std::path::Path;

use cheevo_core::achievements::{Achievement, PlayMode, Unlock};
use cheevo_core::config::Config;
use cheevo_core::roles::Role;
use cheevo_core::state::{AppState, LastGame};
use cheevo_core::storage::{AppPaths, System, load_state, save_config, save_state};
use time::macros::datetime;

fn paths(dir: &Path) -> AppPaths {
    AppPaths {
        config_dir: dir.join("config"),
        log_dir: dir.join("logs"),
    }
}

fn resolve(system: System, env: &[(&str, &str)]) -> Option<AppPaths> {
    AppPaths::resolve(system, "CheevoPresence", |key| {
        env.iter()
            .find(|(name, _)| *name == key)
            .map(|(_, value)| OsString::from(value))
    })
}

fn state() -> AppState {
    AppState {
        last_game: Some(LastGame {
            id: 1588,
            title: "Metroid Fusion".to_owned(),
            console_name: "Game Boy Advance".to_owned(),
            image_icon: Some("/Images/001588.png".to_owned()),
            achievements: vec![
                Achievement {
                    unlock: Unlock::Hardcore,
                    badge: Some("250336".to_owned()),
                },
                Achievement {
                    unlock: Unlock::Locked,
                    badge: None,
                },
            ],
            mode: Some(PlayMode::Hardcore),
            playtime_seconds: Some(22330),
            seen_at: datetime!(2026-12-21 13:04 UTC),
        }),
        last_update_check: Some(datetime!(2026-12-21 12:00 UTC)),
        notified_version: Some("2.1.0".to_owned()),
        role: Some(Role::CodeReviewer),
    }
}

#[cfg(unix)]
#[test]
fn folders_match_the_ones_1_5_uses() {
    let linux = resolve(System::Linux, &[("HOME", "/home/bob")]).unwrap();
    assert_eq!(
        Path::new("/home/bob/.config/CheevoPresence/config.json"),
        linux.config_file()
    );
    assert_eq!(
        Path::new("/home/bob/.local/state/CheevoPresence/logs/cheevo.log"),
        linux.log_file()
    );

    let xdg = [
        ("HOME", "/home/bob"),
        ("XDG_CONFIG_HOME", "~/settings"),
        ("XDG_STATE_HOME", "relative"),
    ];
    let linux = resolve(System::Linux, &xdg).unwrap();
    assert_eq!(
        Path::new("/home/bob/settings/CheevoPresence"),
        linux.config_dir
    );
    assert_eq!(
        Path::new("/home/bob/.local/state/CheevoPresence/logs"),
        linux.log_dir
    );

    let mac = resolve(System::Mac, &[("HOME", "/Users/bob")]).unwrap();
    assert_eq!(
        Path::new("/Users/bob/Library/Application Support/CheevoPresence/logs/cheevo.log"),
        mac.log_file()
    );
}

#[test]
fn windows_uses_the_roaming_folder() {
    let windows = resolve(System::Windows, &[("APPDATA", "roaming")]).unwrap();
    let dir = Path::new("roaming").join("CheevoPresence");
    assert_eq!(dir.join("config.json"), windows.config_file());
    assert_eq!(dir.join("logs").join("cheevo.log"), windows.log_file());
    assert_eq!(None, resolve(System::Windows, &[("APPDATA", "")]));
}

#[test]
fn config_is_replaced_and_leaves_no_temporary_files() {
    let dir = tempfile::tempdir().unwrap();
    let paths = paths(dir.path());
    let config = Config {
        username: "bob".to_owned(),
        ..Config::default()
    };

    save_config(&paths, &Config::default()).unwrap();
    save_config(&paths, &config).unwrap();

    let saved = fs::read_to_string(paths.config_file()).unwrap();
    assert_eq!(config, serde_json::from_str(&saved).unwrap());
    assert_eq!(1, fs::read_dir(&paths.config_dir).unwrap().count());
}

#[cfg(unix)]
#[test]
fn files_are_readable_only_by_the_user() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let paths = paths(dir.path());
    save_config(&paths, &Config::default()).unwrap();
    let mode = fs::metadata(paths.config_file())
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(0o600, mode & 0o777);
}

#[test]
fn state_round_trips() {
    let dir = tempfile::tempdir().unwrap();
    let paths = paths(dir.path());
    assert_eq!(AppState::default(), load_state(&paths));
    save_state(&paths, &state()).unwrap();
    assert_eq!(state(), load_state(&paths));
}

#[test]
fn a_broken_state_entry_only_resets_itself() {
    let dir = tempfile::tempdir().unwrap();
    let paths = paths(dir.path());
    fs::create_dir_all(&paths.config_dir).unwrap();

    fs::write(paths.state_file(), "{broken").unwrap();
    assert_eq!(AppState::default(), load_state(&paths));

    let raw =
        r#"{"last_game": {"id": "x"}, "last_update_check": "yesterday", "role": "developer"}"#;
    fs::write(paths.state_file(), raw).unwrap();
    let expected = AppState {
        role: Some(Role::Developer),
        ..AppState::default()
    };
    assert_eq!(expected, load_state(&paths));
}
