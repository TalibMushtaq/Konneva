#![forbid(unsafe_code)]

//! Credential storage for Konneva.
//!
//! Two implementations are provided:
//! - [`OsKeyringVault`]: the OS credential store (Windows Credential Manager or
//!   Linux Secret Service), with read-back verification.
//! - [`SessionVault`]: an in-memory fallback for “this session only”. It never
//!   touches disk.
//!
//! There is intentionally no plaintext file fallback.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use konneva_types::{CredRef, Credentials, ExposeSecret, SafeMsg};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use zeroize::{Zeroize, ZeroizeOnDrop};

pub use konneva_types::KeyringStatus as VaultStatus;

pub const DEFAULT_SERVICE: &str = "dev.konneva.credentials";

#[derive(Debug, Error)]
pub enum VaultError {
    #[error("the credential store is locked")]
    Locked,
    #[error("the credential store is unavailable")]
    Unavailable,
    #[error("credential entry not found")]
    Missing,
    #[error("the saved credential data is invalid")]
    InvalidData,
    #[error("credential read-back did not match the saved value")]
    ReadBackFailed,
    #[error("credential store error: {0}")]
    Backend(SafeMsg),
}

impl VaultError {
    pub fn status(&self) -> VaultStatus {
        match self {
            Self::Locked => VaultStatus::Locked,
            Self::Unavailable => VaultStatus::Unavailable,
            Self::Missing => VaultStatus::Ok,
            Self::InvalidData | Self::ReadBackFailed => {
                VaultStatus::Error(SafeMsg::new("credential data could not be verified"))
            }
            Self::Backend(message) => VaultStatus::Error(message.clone()),
        }
    }
}

pub trait CredentialVault: Send + Sync {
    fn backend_name(&self) -> &'static str;

    /// Cheap status check. Use [`Self::self_test`] for a real round-trip.
    fn status(&self) -> VaultStatus;

    /// Write/read/delete a random sentinel entry.
    fn self_test(&self) -> VaultStatus;

    fn load(&self, credential_ref: &CredRef) -> Result<Option<Credentials>, VaultError>;

    /// Save and read back; success is not reported until the read-back matches.
    fn save(&self, credential_ref: &CredRef, credentials: &Credentials) -> Result<(), VaultError>;

    fn clear(&self, credential_ref: &CredRef) -> Result<(), VaultError>;
}

#[derive(Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
struct StoredCredentials {
    username: String,
    password: String,
}

fn encode(credentials: &Credentials) -> Result<Vec<u8>, VaultError> {
    let stored = StoredCredentials {
        username: credentials.username.expose_secret().to_string(),
        password: credentials.password.expose_secret().to_string(),
    };
    serde_json::to_vec(&stored).map_err(|_| VaultError::InvalidData)
}

fn decode(bytes: &[u8]) -> Result<Credentials, VaultError> {
    let stored: StoredCredentials =
        serde_json::from_slice(bytes).map_err(|_| VaultError::InvalidData)?;
    Ok(Credentials::new(
        stored.username.clone(),
        stored.password.clone(),
    ))
}

fn sentinel_ref() -> Result<CredRef, VaultError> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| VaultError::InvalidData)?
        .as_nanos();
    CredRef::new(format!(
        "__konneva_selftest_{}_{}",
        std::process::id(),
        nanos
    ))
    .map_err(|_| VaultError::InvalidData)
}

fn keyring_error(error: keyring_core::Error) -> VaultError {
    use keyring_core::Error;

    match error {
        Error::NoEntry => VaultError::Missing,
        Error::NoStorageAccess(_) => VaultError::Locked,
        Error::NoDefaultStore | Error::PlatformFailure(_) | Error::NotSupportedByStore(_) => {
            VaultError::Unavailable
        }
        Error::Invalid(_, _)
        | Error::TooLong(_, _)
        | Error::BadEncoding(_)
        | Error::BadDataFormat(_, _)
        | Error::BadStoreFormat(_)
        | Error::Ambiguous(_) => {
            VaultError::Backend(SafeMsg::new("credential store rejected the entry"))
        }
        _ => VaultError::Backend(SafeMsg::new("credential store error")),
    }
}

/// OS-backed credential vault.
///
/// The store is selected explicitly at construction. Release builds never use
/// the keyring-core sample/mock store.
pub struct OsKeyringVault {
    service: String,
    backend: &'static str,
}

impl OsKeyringVault {
    pub fn new(service: impl Into<String>) -> Result<Self, VaultError> {
        let backend = install_platform_store()?;
        Ok(Self {
            service: service.into(),
            backend,
        })
    }

    pub fn new_default() -> Result<Self, VaultError> {
        Self::new(DEFAULT_SERVICE)
    }

    fn entry(&self, credential_ref: &CredRef) -> Result<keyring_core::Entry, VaultError> {
        keyring_core::Entry::new(&self.service, credential_ref.as_str()).map_err(keyring_error)
    }
}

impl CredentialVault for OsKeyringVault {
    fn backend_name(&self) -> &'static str {
        self.backend
    }

    fn status(&self) -> VaultStatus {
        VaultStatus::Ok
    }

    fn self_test(&self) -> VaultStatus {
        let Ok(sentinel) = sentinel_ref() else {
            return VaultStatus::Error(SafeMsg::new("could not create a keyring self-test entry"));
        };
        let credentials = Credentials::new("selftest", "selftest");

        if let Err(error) = self.save(&sentinel, &credentials) {
            return error.status();
        }

        let result = match self.load(&sentinel) {
            Ok(Some(loaded)) => {
                if loaded.username.expose_secret() == credentials.username.expose_secret()
                    && loaded.password.expose_secret() == credentials.password.expose_secret()
                {
                    VaultStatus::Ok
                } else {
                    VaultStatus::Error(SafeMsg::new("keyring self-test read-back mismatch"))
                }
            }
            Ok(None) => VaultStatus::Error(SafeMsg::new("keyring self-test lost its entry")),
            Err(error) => error.status(),
        };

        let _ = self.clear(&sentinel);
        result
    }

    fn load(&self, credential_ref: &CredRef) -> Result<Option<Credentials>, VaultError> {
        let entry = self.entry(credential_ref)?;

        match entry.get_secret() {
            Ok(mut bytes) => {
                let decoded = decode(&bytes);
                bytes.zeroize();
                decoded.map(Some)
            }
            Err(keyring_core::Error::NoEntry) => Ok(None),
            Err(error) => Err(keyring_error(error)),
        }
    }

    fn save(&self, credential_ref: &CredRef, credentials: &Credentials) -> Result<(), VaultError> {
        let entry = self.entry(credential_ref)?;
        let mut bytes = encode(credentials)?;

        let write = entry.set_secret(&bytes);
        bytes.zeroize();
        write.map_err(keyring_error)?;

        let mut read_back = entry.get_secret().map_err(keyring_error)?;
        let decoded = decode(&read_back);
        read_back.zeroize();
        let decoded = decoded?;

        if decoded.username.expose_secret() != credentials.username.expose_secret()
            || decoded.password.expose_secret() != credentials.password.expose_secret()
        {
            let _ = self.clear(credential_ref);
            return Err(VaultError::ReadBackFailed);
        }

        Ok(())
    }

    fn clear(&self, credential_ref: &CredRef) -> Result<(), VaultError> {
        let entry = self.entry(credential_ref)?;

        match entry.delete_credential() {
            Ok(()) | Err(keyring_core::Error::NoEntry) => Ok(()),
            Err(error) => Err(keyring_error(error)),
        }
    }
}

#[cfg(target_os = "linux")]
fn install_platform_store() -> Result<&'static str, VaultError> {
    let store = zbus_secret_service_keyring_store::Store::new().map_err(keyring_error)?;
    keyring_core::set_default_store(store);
    Ok("secret-service")
}

#[cfg(target_os = "windows")]
fn install_platform_store() -> Result<&'static str, VaultError> {
    let store = windows_native_keyring_store::Store::new().map_err(keyring_error)?;
    keyring_core::set_default_store(store);
    Ok("windows-credential-manager")
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn install_platform_store() -> Result<&'static str, VaultError> {
    Err(VaultError::Unavailable)
}

/// Memory-only fallback for “this session only”.
///
/// There is no file I/O and no serialization to disk.
#[derive(Default)]
pub struct SessionVault {
    entries: Mutex<HashMap<String, Credentials>>,
}

impl SessionVault {
    pub fn new() -> Self {
        Self::default()
    }
}

impl CredentialVault for SessionVault {
    fn backend_name(&self) -> &'static str {
        "session-memory"
    }

    fn status(&self) -> VaultStatus {
        VaultStatus::Ok
    }

    fn self_test(&self) -> VaultStatus {
        let Ok(sentinel) = sentinel_ref() else {
            return VaultStatus::Error(SafeMsg::new("could not create a session self-test entry"));
        };
        let credentials = Credentials::new("selftest", "selftest");

        if let Err(error) = self.save(&sentinel, &credentials) {
            return error.status();
        }

        let result = match self.load(&sentinel) {
            Ok(Some(loaded)) => {
                if loaded.username.expose_secret() == credentials.username.expose_secret()
                    && loaded.password.expose_secret() == credentials.password.expose_secret()
                {
                    VaultStatus::Ok
                } else {
                    VaultStatus::Error(SafeMsg::new("session self-test read-back mismatch"))
                }
            }
            Ok(None) => VaultStatus::Error(SafeMsg::new("session self-test lost its entry")),
            Err(error) => error.status(),
        };

        let _ = self.clear(&sentinel);
        result
    }

    fn load(&self, credential_ref: &CredRef) -> Result<Option<Credentials>, VaultError> {
        let entries = self
            .entries
            .lock()
            .map_err(|_| VaultError::Backend(SafeMsg::new("session vault lock poisoned")))?;
        Ok(entries.get(credential_ref.as_str()).cloned())
    }

    fn save(&self, credential_ref: &CredRef, credentials: &Credentials) -> Result<(), VaultError> {
        let mut entries = self
            .entries
            .lock()
            .map_err(|_| VaultError::Backend(SafeMsg::new("session vault lock poisoned")))?;
        entries.insert(credential_ref.as_str().to_string(), credentials.clone());
        Ok(())
    }

    fn clear(&self, credential_ref: &CredRef) -> Result<(), VaultError> {
        let mut entries = self
            .entries
            .lock()
            .map_err(|_| VaultError::Backend(SafeMsg::new("session vault lock poisoned")))?;
        entries.remove(credential_ref.as_str());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cred_ref() -> CredRef {
        CredRef::new("college").expect("valid credential ref")
    }

    fn credentials() -> Credentials {
        Credentials::new("student@example.edu", "correct-horse-battery")
    }

    fn assert_same(actual: &Credentials, expected: &Credentials) {
        assert_eq!(
            actual.username.expose_secret(),
            expected.username.expose_secret()
        );
        assert_eq!(
            actual.password.expose_secret(),
            expected.password.expose_secret()
        );
    }

    #[test]
    fn session_vault_round_trips() {
        let vault = SessionVault::new();
        vault.save(&cred_ref(), &credentials()).expect("save");

        let loaded = vault.load(&cred_ref()).expect("load").expect("entry");
        assert_same(&loaded, &credentials());

        vault.clear(&cred_ref()).expect("clear");
        assert!(vault.load(&cred_ref()).expect("load").is_none());
    }

    #[test]
    fn session_vault_reports_ok() {
        let vault = SessionVault::new();
        assert_eq!(vault.status(), VaultStatus::Ok);
        assert_eq!(vault.self_test(), VaultStatus::Ok);
        assert_eq!(vault.backend_name(), "session-memory");
    }

    #[test]
    fn encode_decode_round_trip() {
        let mut encoded = encode(&credentials()).expect("encode");
        let decoded = decode(&encoded).expect("decode");
        assert_same(&decoded, &credentials());
        encoded.zeroize();
    }

    #[test]
    fn missing_entry_is_not_an_error() {
        let vault = SessionVault::new();
        assert!(vault.load(&cred_ref()).expect("load").is_none());
    }

    #[test]
    fn error_statuses_are_typed() {
        assert_eq!(VaultError::Locked.status(), VaultStatus::Locked);
        assert_eq!(VaultError::Unavailable.status(), VaultStatus::Unavailable);
        assert_eq!(VaultError::Missing.status(), VaultStatus::Ok);
        assert!(matches!(
            VaultError::ReadBackFailed.status(),
            VaultStatus::Error(_)
        ));
    }

    #[test]
    #[ignore = "requires a real OS keyring; run on a desktop session"]
    fn os_keyring_round_trip() {
        let vault = OsKeyringVault::new_default().expect("OS keyring should initialize");
        let reference = cred_ref();

        vault.save(&reference, &credentials()).expect("save");
        let loaded = vault.load(&reference).expect("load").expect("entry");
        assert_same(&loaded, &credentials());
        vault.clear(&reference).expect("clear");
    }
}
