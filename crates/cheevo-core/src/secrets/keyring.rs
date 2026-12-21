use keyring::v1::{Entry, Error};

use super::{ApiKey, KEY_ACCOUNT, KeyLocation, KeyStore, KeyStoreError};

pub struct Keyring {
    service: String,
}

impl Keyring {
    pub fn new(service: &str) -> Self {
        Self {
            service: service.to_owned(),
        }
    }

    fn entry(&self) -> Result<Entry, KeyStoreError> {
        Entry::new(&self.service, KEY_ACCOUNT).map_err(unavailable)
    }
}

impl KeyStore for Keyring {
    fn load(&self) -> Result<Option<ApiKey>, KeyStoreError> {
        match self.entry()?.get_password() {
            Ok(password) => Ok(ApiKey::new(&password)),
            Err(Error::NoEntry) => Ok(None),
            Err(error) => Err(unavailable(error)),
        }
    }

    fn save(&self, key: &ApiKey) -> Result<(), KeyStoreError> {
        self.entry()?
            .set_password(key.expose())
            .map_err(unavailable)?;
        if self.load()?.as_ref() == Some(key) {
            Ok(())
        } else {
            Err(KeyStoreError::NotKept)
        }
    }

    fn delete(&self) -> Result<(), KeyStoreError> {
        match self.entry()?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(error) => Err(unavailable(error)),
        }
    }

    fn location(&self) -> KeyLocation {
        KeyLocation::Keyring
    }
}

fn unavailable(error: Error) -> KeyStoreError {
    KeyStoreError::Unavailable(error.to_string())
}
