use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use super::ApiKey;

pub trait LegacyKeys {
    fn read(&self, stored: &str) -> Option<ApiKey>;
    fn release(&self, stored: &str);
}

pub struct SystemLegacyKeys {
    #[cfg_attr(not(target_os = "macos"), expect(dead_code))]
    service: String,
}

impl SystemLegacyKeys {
    pub fn new(service: &str) -> Self {
        Self {
            service: service.to_owned(),
        }
    }
}

#[cfg(target_os = "macos")]
impl LegacyKeys for SystemLegacyKeys {
    fn read(&self, stored: &str) -> Option<ApiKey> {
        match KeychainItem::parse(stored) {
            Some(item) => item.read(),
            None => plain_text(decode(stored)?),
        }
    }

    // macOS asks for permission when an app overwrites an item that another program created.
    fn release(&self, stored: &str) {
        if let Some(item) = KeychainItem::parse(stored)
            && item.service == self.service
            && item.account == super::KEY_ACCOUNT
        {
            item.delete();
        }
    }
}

#[cfg(windows)]
impl LegacyKeys for SystemLegacyKeys {
    fn read(&self, stored: &str) -> Option<ApiKey> {
        plain_text(unprotect(&decode(stored)?)?)
    }

    fn release(&self, _stored: &str) {}
}

#[cfg(not(any(windows, target_os = "macos")))]
impl LegacyKeys for SystemLegacyKeys {
    fn read(&self, stored: &str) -> Option<ApiKey> {
        plain_text(decode(stored)?)
    }

    fn release(&self, _stored: &str) {}
}

fn decode(stored: &str) -> Option<Vec<u8>> {
    STANDARD.decode(stored.trim()).ok()
}

fn plain_text(bytes: Vec<u8>) -> Option<ApiKey> {
    ApiKey::new(&String::from_utf8(bytes).ok()?)
}

#[cfg(windows)]
#[expect(unsafe_code)]
fn unprotect(protected: &[u8]) -> Option<Vec<u8>> {
    use std::ptr::{null, null_mut};

    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptUnprotectData,
    };

    let input = CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(protected.len()).ok()?,
        pbData: protected.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    unsafe {
        let succeeded = CryptUnprotectData(
            &raw const input,
            null_mut(),
            null(),
            null(),
            null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &raw mut output,
        );
        if succeeded == 0 || output.pbData.is_null() {
            return None;
        }
        let plain = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        LocalFree(output.pbData.cast());
        Some(plain)
    }
}

#[cfg(any(target_os = "macos", test))]
#[derive(Debug, PartialEq, Eq)]
struct KeychainItem<'a> {
    service: &'a str,
    account: &'a str,
}

#[cfg(any(target_os = "macos", test))]
impl<'a> KeychainItem<'a> {
    fn parse(stored: &'a str) -> Option<Self> {
        let (service, account) = stored.trim().strip_prefix("keychain://")?.split_once('/')?;
        (!service.is_empty() && !account.is_empty()).then_some(Self { service, account })
    }
}

#[cfg(target_os = "macos")]
impl KeychainItem<'_> {
    fn read(&self) -> Option<ApiKey> {
        let output = self.security("find-generic-password", &["-w"])?;
        ApiKey::new(&String::from_utf8(output).ok()?)
    }

    fn delete(&self) {
        let _ = self.security("delete-generic-password", &[]);
    }

    fn security(&self, command: &str, options: &[&str]) -> Option<Vec<u8>> {
        let output = std::process::Command::new("/usr/bin/security")
            .args([command, "-a", self.account, "-s", self.service])
            .args(options)
            .output()
            .ok()?;
        output.status.success().then_some(output.stdout)
    }
}

#[cfg(test)]
mod tests {
    use super::KeychainItem;

    #[test]
    fn keychain_tokens_name_the_service_and_the_account() {
        assert_eq!(
            Some(KeychainItem {
                service: "org.denzi.cheevopresence",
                account: "retroachievements-api-key",
            }),
            KeychainItem::parse("keychain://org.denzi.cheevopresence/retroachievements-api-key")
        );
        for token in [
            "",
            "dGVzdA==",
            "keychain://",
            "keychain:///x",
            "keychain://x/",
        ] {
            assert_eq!(None, KeychainItem::parse(token), "{token}");
        }
    }
}
