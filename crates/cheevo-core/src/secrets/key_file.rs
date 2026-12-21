use std::fs;
use std::io::{self, ErrorKind};
use std::path::PathBuf;

use tracing::Level;

use super::{ApiKey, KeyLocation, KeyStore, KeyStoreError};
use crate::log::Area;
use crate::log_event;
use crate::storage::write_private;

pub struct KeyFile {
    path: PathBuf,
}

impl KeyFile {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl KeyStore for KeyFile {
    fn load(&self) -> Result<Option<ApiKey>, KeyStoreError> {
        match fs::read_to_string(&self.path) {
            Ok(contents) => Ok(ApiKey::new(&contents)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(unavailable(&error)),
        }
    }

    fn save(&self, key: &ApiKey) -> Result<(), KeyStoreError> {
        write_private(&self.path, key.expose().as_bytes()).map_err(|error| unavailable(&error))
    }

    fn delete(&self) -> Result<(), KeyStoreError> {
        match fs::remove_file(&self.path) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(unavailable(&error)),
            _ => Ok(()),
        }
    }

    fn location(&self) -> KeyLocation {
        KeyLocation::File
    }
}

pub struct KeyringOrFile<K> {
    keyring: K,
    file: KeyFile,
}

impl<K: KeyStore> KeyringOrFile<K> {
    pub fn new(keyring: K, file: KeyFile) -> Self {
        Self { keyring, file }
    }
}

// The file only exists while the keyring refuses the key, so it is never the older copy.
impl<K: KeyStore> KeyStore for KeyringOrFile<K> {
    fn load(&self) -> Result<Option<ApiKey>, KeyStoreError> {
        match self.file.load()? {
            Some(key) => Ok(Some(key)),
            None => self.keyring.load(),
        }
    }

    fn save(&self, key: &ApiKey) -> Result<(), KeyStoreError> {
        match self.keyring.save(key) {
            Ok(()) => self.file.delete(),
            Err(error) => {
                log_event!(
                    Level::WARN,
                    Area::Config,
                    "keyring_unavailable",
                    fallback = "file",
                    detail = error.to_string(),
                );
                self.file.save(key)
            }
        }
    }

    fn delete(&self) -> Result<(), KeyStoreError> {
        let had_file = self.location() == KeyLocation::File;
        self.file.delete()?;
        match self.keyring.delete() {
            Err(_) if had_file => Ok(()),
            result => result,
        }
    }

    fn location(&self) -> KeyLocation {
        if self.file.path.exists() {
            KeyLocation::File
        } else {
            KeyLocation::Keyring
        }
    }
}

fn unavailable(error: &io::Error) -> KeyStoreError {
    KeyStoreError::Unavailable(error.kind().to_string())
}
