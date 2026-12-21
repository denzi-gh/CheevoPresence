use std::fs;
use std::io::{self, ErrorKind};

use serde_json::Value;
use tracing::Level;

use crate::config::{ClearAfter, Config, SCHEMA_VERSION, to_int};
use crate::log::Area;
use crate::log_event;
use crate::secrets::{ApiKey, KeyStore, LegacyKeys};
use crate::storage::{AppPaths, read_json, save_config, write_json};

const OLD_DEFAULT_TIMEOUT_SECONDS: i64 = 130;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyState {
    Ready(ApiKey),
    NotKept(ApiKey),
    Missing,
    Unreadable,
}

impl KeyState {
    pub fn key(&self) -> Option<&ApiKey> {
        match self {
            Self::Ready(key) | Self::NotKept(key) => Some(key),
            Self::Missing | Self::Unreadable => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub config: Config,
    pub key: KeyState,
}

pub fn load_settings(
    paths: &AppPaths,
    old_paths: &AppPaths,
    keys: &dyn KeyStore,
    legacy: &dyn LegacyKeys,
) -> Settings {
    let own = read_config(paths);
    let in_place = own.is_some() || paths == old_paths;
    let raw = if in_place {
        own
    } else {
        read_json(&old_paths.config_file()).ok().flatten()
    };
    match raw {
        Some(raw) if schema_version(&raw) < i64::from(SCHEMA_VERSION) => {
            migrate(&raw, in_place, paths, keys, legacy)
        }
        raw => Settings {
            config: raw.map(Config::from).unwrap_or_default(),
            key: load_key(keys),
        },
    }
}

fn read_config(paths: &AppPaths) -> Option<Value> {
    let path = paths.config_file();
    match read_json(&path) {
        Ok(raw) => {
            log_event!(
                Level::INFO,
                Area::Config,
                "load",
                path = path.as_path(),
                exists = raw.is_some(),
            );
            raw
        }
        Err(error) => {
            log_event!(
                Level::WARN,
                Area::Config,
                "load_failed",
                path = path.as_path(),
                error_type = error.kind().to_string(),
            );
            let broken = matches!(
                error.kind(),
                ErrorKind::InvalidData | ErrorKind::UnexpectedEof
            );
            if broken {
                let _ = fs::rename(&path, paths.broken_file());
            }
            None
        }
    }
}

fn load_key(keys: &dyn KeyStore) -> KeyState {
    match keys.load() {
        Ok(Some(key)) => KeyState::Ready(key),
        Ok(None) => KeyState::Missing,
        Err(error) => {
            log_event!(
                Level::WARN,
                Area::Config,
                "key_unavailable",
                detail = error.to_string(),
            );
            KeyState::Unreadable
        }
    }
}

fn migrate(
    raw: &Value,
    in_place: bool,
    paths: &AppPaths,
    keys: &dyn KeyStore,
    legacy: &dyn LegacyKeys,
) -> Settings {
    let config = Config {
        clear_after: ClearAfter::from_timeout_seconds(
            to_int(&raw["timeout"]).unwrap_or(OLD_DEFAULT_TIMEOUT_SECONDS),
        ),
        ..Config::from(raw)
    };
    let key = move_key(raw, keys, legacy);
    let written = match key {
        KeyState::NotKept(_) => false,
        _ => write_migrated(raw, &config, in_place, paths).is_ok(),
    };
    log_event!(
        Level::INFO,
        Area::Config,
        "migrate",
        from_schema = schema_version(raw),
        success = written,
        apikey_present = key.key().is_some(),
    );
    Settings { config, key }
}

fn move_key(raw: &Value, keys: &dyn KeyStore, legacy: &dyn LegacyKeys) -> KeyState {
    let stored = raw["apikey_protected"].as_str().unwrap_or("").trim();
    let plain = raw["apikey"].as_str().and_then(ApiKey::new);
    let Some(key) = plain.or_else(|| legacy.read(stored)) else {
        return if stored.is_empty() {
            KeyState::Missing
        } else {
            KeyState::Unreadable
        };
    };
    legacy.release(stored);
    match keys.save(&key) {
        Ok(()) => KeyState::Ready(key),
        Err(error) => {
            log_event!(
                Level::WARN,
                Area::Config,
                "key_not_kept",
                detail = error.to_string(),
            );
            KeyState::NotKept(key)
        }
    }
}

fn write_migrated(
    raw: &Value,
    config: &Config,
    in_place: bool,
    paths: &AppPaths,
) -> io::Result<()> {
    if in_place {
        let mut backup = raw.clone();
        if let Some(fields) = backup.as_object_mut() {
            fields.remove("apikey");
            fields.remove("apikey_protected");
        }
        write_json(&paths.backup_file(), &backup)?;
    }
    save_config(paths, config)
}

fn schema_version(raw: &Value) -> i64 {
    to_int(&raw["schema_version"]).unwrap_or(0)
}
