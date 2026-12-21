use std::sync::Mutex;

use cheevo_core::log::redact;
use cheevo_core::secrets::{
    ApiKey, KeyFile, KeyLocation, KeyStore, KeyStoreError, KeyringOrFile, LegacyKeys,
    SystemLegacyKeys,
};

#[derive(Default)]
struct FakeKeyring {
    key: Mutex<Option<ApiKey>>,
    locked: Mutex<bool>,
}

impl FakeKeyring {
    fn check(&self) -> Result<(), KeyStoreError> {
        if *self.locked.lock().unwrap() {
            Err(KeyStoreError::Unavailable("no keyring".to_owned()))
        } else {
            Ok(())
        }
    }
}

impl KeyStore for &FakeKeyring {
    fn load(&self) -> Result<Option<ApiKey>, KeyStoreError> {
        self.check()?;
        Ok(self.key.lock().unwrap().clone())
    }

    fn save(&self, key: &ApiKey) -> Result<(), KeyStoreError> {
        self.check()?;
        *self.key.lock().unwrap() = Some(key.clone());
        Ok(())
    }

    fn delete(&self) -> Result<(), KeyStoreError> {
        self.check()?;
        *self.key.lock().unwrap() = None;
        Ok(())
    }

    fn location(&self) -> KeyLocation {
        KeyLocation::Keyring
    }
}

fn key(value: &str) -> ApiKey {
    ApiKey::new(value).unwrap()
}

#[test]
fn keys_are_trimmed_and_never_printed() {
    let key = key("  top-secret-key\n");
    assert_eq!("top-secret-key", key.expose());
    assert_eq!("ApiKey(<redacted>)", format!("{key:?}"));
    assert_eq!("got <redacted>", redact("got top-secret-key"));
    assert_eq!(None, ApiKey::new("  "));
}

#[test]
fn a_working_keyring_leaves_no_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("api-key");
    let keyring = FakeKeyring::default();
    let store = KeyringOrFile::new(&keyring, KeyFile::new(path.clone()));

    assert_eq!(None, store.load().unwrap());
    store.save(&key("first")).unwrap();

    assert_eq!(Some(key("first")), store.load().unwrap());
    assert_eq!(KeyLocation::Keyring, store.location());
    assert!(!path.exists());
}

#[test]
fn a_refusing_keyring_falls_back_to_a_private_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("api-key");
    let keyring = FakeKeyring::default();
    let store = KeyringOrFile::new(&keyring, KeyFile::new(path.clone()));
    store.save(&key("first")).unwrap();

    *keyring.locked.lock().unwrap() = true;
    assert!(store.load().is_err());
    store.save(&key("second")).unwrap();

    assert_eq!(Some(key("second")), store.load().unwrap());
    assert_eq!(KeyLocation::File, store.location());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(0o600, mode & 0o777);
    }

    *keyring.locked.lock().unwrap() = false;
    assert_eq!(Some(key("second")), store.load().unwrap());
    store.save(&key("third")).unwrap();
    assert_eq!(Some(key("third")), store.load().unwrap());
    assert!(!path.exists());
}

#[test]
fn deleting_removes_both_copies() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("api-key");
    let keyring = FakeKeyring::default();
    let store = KeyringOrFile::new(&keyring, KeyFile::new(path.clone()));

    store.save(&key("first")).unwrap();
    store.delete().unwrap();
    assert_eq!(None, store.load().unwrap());

    *keyring.locked.lock().unwrap() = true;
    assert!(store.delete().is_err());
    store.save(&key("second")).unwrap();
    store.delete().unwrap();
    assert!(!path.exists());
}

#[test]
fn unusable_old_keys_are_rejected() {
    let legacy = SystemLegacyKeys::new("org.denzi.cheevopresence.test");
    for stored in ["", "not base64!", "/w=="] {
        assert_eq!(None, legacy.read(stored), "{stored}");
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
#[test]
fn old_linux_keys_are_plain_base64() {
    let legacy = SystemLegacyKeys::new("org.denzi.cheevopresence.test");
    assert_eq!(Some(key("test-key")), legacy.read("dGVzdC1rZXk="));
}
