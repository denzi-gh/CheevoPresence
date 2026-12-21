mod key_file;
mod keyring;
mod legacy;

use std::fmt;

use serde::Serialize;

use crate::log::{REDACTED, register_secret};
use crate::storage::{AppPaths, System};

pub use self::key_file::{KeyFile, KeyringOrFile};
pub use self::keyring::Keyring;
pub use self::legacy::{LegacyKeys, SystemLegacyKeys};

pub const KEY_SERVICE: &str = "org.denzi.cheevopresence";
pub const KEY_ACCOUNT: &str = "retroachievements-api-key";

#[derive(Clone, PartialEq, Eq)]
pub struct ApiKey(String);

impl ApiKey {
    pub fn new(value: &str) -> Option<Self> {
        let value = value.trim();
        if value.is_empty() {
            return None;
        }
        register_secret(value);
        Some(Self(value.to_owned()))
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for ApiKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "ApiKey({REDACTED})")
    }
}

#[derive(Debug, thiserror::Error)]
pub enum KeyStoreError {
    #[error("the key store is not available: {0}")]
    Unavailable(String),
    #[error("the key store did not keep the key")]
    NotKept,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyLocation {
    Keyring,
    File,
}

pub trait KeyStore: Send + Sync {
    fn load(&self) -> Result<Option<ApiKey>, KeyStoreError>;
    fn save(&self, key: &ApiKey) -> Result<(), KeyStoreError>;
    fn delete(&self) -> Result<(), KeyStoreError>;
    fn location(&self) -> KeyLocation;
}

pub fn system_key_store(paths: &AppPaths, service: &str) -> Box<dyn KeyStore> {
    let keyring = Keyring::new(service);
    if System::CURRENT == System::Linux {
        Box::new(KeyringOrFile::new(keyring, KeyFile::new(paths.key_file())))
    } else {
        Box::new(keyring)
    }
}
