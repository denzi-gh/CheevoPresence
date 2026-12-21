use std::fs;
use std::path::Path;
use std::sync::Mutex;

use cheevo_core::config::{ClearAfter, Config};
use cheevo_core::secrets::{ApiKey, KeyLocation, KeyStore, KeyStoreError, LegacyKeys};
use cheevo_core::settings::{KeyState, Settings, load_settings};
use cheevo_core::storage::{AppPaths, save_config};
use serde_json::{Value, json};
use tempfile::TempDir;

const CONFIG_1_5: &str = include_str!("fixtures/config-1.5.json");

#[derive(Default)]
struct Keys {
    key: Mutex<Option<ApiKey>>,
    refuses: Mutex<bool>,
}

impl KeyStore for Keys {
    fn load(&self) -> Result<Option<ApiKey>, KeyStoreError> {
        if *self.refuses.lock().unwrap() {
            return Err(KeyStoreError::Unavailable("locked".to_owned()));
        }
        Ok(self.key.lock().unwrap().clone())
    }

    fn save(&self, key: &ApiKey) -> Result<(), KeyStoreError> {
        if *self.refuses.lock().unwrap() {
            return Err(KeyStoreError::NotKept);
        }
        *self.key.lock().unwrap() = Some(key.clone());
        Ok(())
    }

    fn delete(&self) -> Result<(), KeyStoreError> {
        *self.key.lock().unwrap() = None;
        Ok(())
    }

    fn location(&self) -> KeyLocation {
        KeyLocation::Keyring
    }
}

struct Legacy;

impl LegacyKeys for Legacy {
    fn read(&self, stored: &str) -> Option<ApiKey> {
        match stored {
            "dGVzdC1rZXk=" => ApiKey::new("test-key"),
            _ => ApiKey::new(stored.strip_prefix("protected:")?),
        }
    }

    fn release(&self, _stored: &str) {}
}

struct App {
    dir: TempDir,
    keys: Keys,
}

impl App {
    fn new() -> Self {
        Self {
            dir: tempfile::tempdir().unwrap(),
            keys: Keys::default(),
        }
    }

    fn with(raw: &Value) -> Self {
        let app = Self::new();
        app.write(&app.paths(), &raw.to_string());
        app
    }

    fn paths(&self) -> AppPaths {
        self.named("CheevoPresence")
    }

    fn named(&self, name: &str) -> AppPaths {
        AppPaths {
            config_dir: self.dir.path().join(name),
            log_dir: self.dir.path().join(name).join("logs"),
        }
    }

    fn write(&self, paths: &AppPaths, contents: &str) {
        fs::create_dir_all(&paths.config_dir).unwrap();
        fs::write(paths.config_file(), contents).unwrap();
    }

    fn load(&self) -> Settings {
        load_settings(&self.paths(), &self.paths(), &self.keys, &Legacy)
    }

    fn refuse_keys(&self, refuses: bool) {
        *self.keys.refuses.lock().unwrap() = refuses;
    }
}

fn read(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn key(value: &str) -> ApiKey {
    ApiKey::new(value).unwrap()
}

#[test]
fn a_config_saved_by_1_5_moves_to_schema_3() {
    let app = App::new();
    app.write(&app.paths(), CONFIG_1_5);

    let settings = app.load();

    let expected = Config {
        username: "bob".to_owned(),
        interval: 60,
        clear_after: ClearAfter::Minutes5,
        show_total_playtime: false,
        start_on_boot: true,
        ..Config::default()
    };
    assert_eq!(expected, settings.config);
    assert_eq!(KeyState::Ready(key("test-key")), settings.key);
    assert_eq!(
        serde_json::to_value(&expected).unwrap(),
        read(&app.paths().config_file())
    );
    assert_eq!(settings, app.load());
}

#[test]
fn the_backup_keeps_the_old_values_without_the_key() {
    let app = App::new();
    app.write(&app.paths(), CONFIG_1_5);
    app.load();

    let mut expected: Value = serde_json::from_str(CONFIG_1_5).unwrap();
    expected
        .as_object_mut()
        .unwrap()
        .remove("apikey_protected")
        .unwrap();
    assert_eq!(expected, read(&app.paths().backup_file()));
}

#[test]
fn old_schemas_keep_custom_values_and_raise_short_intervals() {
    for version in [None, Some(json!(0)), Some(json!(1)), Some(json!("invalid"))] {
        for (interval, expected) in [
            (json!(5), 45),
            (json!(30), 45),
            (json!("5"), 45),
            (json!(45), 45),
            (json!(60), 60),
            (json!(120), 120),
            (json!(null), 45),
        ] {
            let mut raw = json!({
                "username": "bob",
                "apikey_protected": "protected:test-key",
                "interval": interval,
                "timeout": 0,
            });
            if let Some(version) = &version {
                raw["schema_version"] = version.clone();
            }
            let settings = App::with(&raw).load();
            assert_eq!(expected, settings.config.interval, "{raw}");
            assert_eq!(ClearAfter::Never, settings.config.clear_after);
            assert_eq!("bob", settings.config.username);
            assert_eq!(KeyState::Ready(key("test-key")), settings.key);
        }
    }
}

#[test]
fn a_missing_timeout_uses_the_default_of_1_5() {
    for raw in [json!({}), json!({"timeout": "soon"})] {
        assert_eq!(
            ClearAfter::Minutes3,
            App::with(&raw).load().config.clear_after
        );
    }
}

#[test]
fn a_plain_key_wins_over_the_protected_one() {
    let app = App::with(&json!({"apikey": " plain ", "apikey_protected": "protected:old"}));
    assert_eq!(KeyState::Ready(key("plain")), app.load().key);
    assert!(
        !fs::read_to_string(app.paths().config_file())
            .unwrap()
            .contains("plain")
    );
}

#[test]
fn the_old_template_migrates_to_the_defaults() {
    let app = App::new();
    app.write(&app.paths(), include_str!("../../../config.example.json"));
    let settings = app.load();
    assert_eq!(Config::default(), settings.config);
    assert_eq!(KeyState::Missing, settings.key);
}

#[test]
fn an_unreadable_key_keeps_the_username() {
    let app = App::with(&json!({"username": "bob", "apikey_protected": "damaged"}));
    let settings = app.load();
    assert_eq!("bob", settings.config.username);
    assert_eq!(KeyState::Unreadable, settings.key);
    assert_eq!(KeyState::Missing, app.load().key);
}

#[test]
fn a_refused_key_leaves_the_old_file_for_the_next_start() {
    let raw = json!({"username": "bob", "apikey_protected": "protected:test-key"});
    let app = App::with(&raw);

    app.refuse_keys(true);
    let settings = app.load();
    assert_eq!("bob", settings.config.username);
    assert_eq!(KeyState::NotKept(key("test-key")), settings.key);
    assert_eq!(raw, read(&app.paths().config_file()));
    assert!(!app.paths().backup_file().exists());

    app.refuse_keys(false);
    assert_eq!(KeyState::Ready(key("test-key")), app.load().key);
    assert_eq!(3, read(&app.paths().config_file())["schema_version"]);
}

#[test]
fn a_damaged_file_is_set_aside() {
    for contents in ["{broken", ""] {
        let app = App::new();
        app.write(&app.paths(), contents);
        let settings = app.load();
        assert_eq!(Config::default(), settings.config);
        assert_eq!(KeyState::Missing, settings.key);
        assert_eq!(
            contents,
            fs::read_to_string(app.paths().broken_file()).unwrap()
        );
        assert!(!app.paths().config_file().exists());
    }
}

#[test]
fn a_first_start_uses_the_defaults_and_writes_nothing() {
    let app = App::new();
    let settings = app.load();
    assert_eq!(Config::default(), settings.config);
    assert_eq!(KeyState::Missing, settings.key);
    assert!(!app.paths().config_dir.exists());
}

#[test]
fn current_configs_are_loaded_as_they_are() {
    let app = App::new();
    let config = Config {
        username: "bob".to_owned(),
        clear_after: ClearAfter::Minutes30,
        ..Config::default()
    };
    save_config(&app.paths(), &config).unwrap();
    app.keys.save(&key("test-key")).unwrap();

    let settings = app.load();
    assert_eq!(config, settings.config);
    assert_eq!(KeyState::Ready(key("test-key")), settings.key);
    assert!(!app.paths().backup_file().exists());

    app.refuse_keys(true);
    assert_eq!(KeyState::Unreadable, app.load().key);
}

#[test]
fn a_development_build_copies_the_old_settings_and_leaves_them_alone() {
    let app = App::new();
    let old = app.paths();
    let own = app.named("CheevoPresence Dev");
    app.write(&old, CONFIG_1_5);

    let settings = load_settings(&own, &old, &app.keys, &Legacy);

    assert_eq!("bob", settings.config.username);
    assert_eq!(KeyState::Ready(key("test-key")), settings.key);
    assert_eq!(CONFIG_1_5, fs::read_to_string(old.config_file()).unwrap());
    assert!(!old.backup_file().exists());
    assert!(!own.backup_file().exists());
    assert_eq!(settings, load_settings(&own, &old, &app.keys, &Legacy));
}
