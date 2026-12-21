use std::path::Path;
use std::process::Command;

use cheevo_core::config::ClearAfter;
use cheevo_core::secrets::{
    ApiKey, KeyLocation, KeyStore, Keyring, SystemLegacyKeys, system_key_store,
};
use cheevo_core::settings::{KeyState, load_settings};
use cheevo_core::storage::AppPaths;

fn save_with_1_5(dir: &Path, service: &str, key: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let python = if cfg!(windows) { "python" } else { "python3" };
    let status = Command::new(python)
        .arg("crates/cheevo-core/tests/fixtures/write_old_config.py")
        .arg(dir)
        .args([service, key])
        .env("PYTHONPATH", ".")
        .current_dir(root)
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
#[ignore = "needs an unlocked OS keyring"]
fn the_keyring_keeps_replaces_and_deletes_a_key() {
    let keyring = Keyring::new("org.denzi.cheevopresence.test.store");
    keyring.delete().unwrap();
    assert_eq!(None, keyring.load().unwrap());
    for value in ["first-key", "second-key"] {
        let key = ApiKey::new(value).unwrap();
        keyring.save(&key).unwrap();
        assert_eq!(Some(key), keyring.load().unwrap());
    }
    keyring.delete().unwrap();
    assert_eq!(None, keyring.load().unwrap());
}

#[test]
#[ignore = "needs an unlocked OS keyring and Python"]
fn settings_saved_by_the_real_1_5_code_migrate() {
    let service = "org.denzi.cheevopresence.test.migration";
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths {
        config_dir: dir.path().to_owned(),
        log_dir: dir.path().join("logs"),
    };
    let keys = system_key_store(&paths, service);
    let legacy = SystemLegacyKeys::new(service);
    let key = ApiKey::new("AbC123xyz789").unwrap();
    keys.delete().unwrap();
    save_with_1_5(dir.path(), service, key.expose());

    let settings = load_settings(&paths, &paths, keys.as_ref(), &legacy);

    assert_eq!("bob", settings.config.username);
    assert_eq!(60, settings.config.interval);
    assert_eq!(ClearAfter::Minutes5, settings.config.clear_after);
    assert!(!settings.config.show_total_playtime);
    assert_eq!(KeyState::Ready(key.clone()), settings.key);
    assert_eq!(KeyLocation::Keyring, keys.location());
    assert_eq!(Some(key), Keyring::new(service).load().unwrap());
    assert_eq!(
        settings,
        load_settings(&paths, &paths, keys.as_ref(), &legacy)
    );
    for file in [paths.config_file(), paths.backup_file()] {
        assert!(!std::fs::read_to_string(file).unwrap().contains("apikey"));
    }
    keys.delete().unwrap();
}
