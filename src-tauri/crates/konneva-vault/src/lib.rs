#![forbid(unsafe_code)]

//! Credential storage for Konneva.
//!
//! Three implementations are provided:
//! - [`PlaintextFileVault`]: the normal credential store. It deliberately saves
//!   readable JSON for this app because the shared campus password is not secret.
//! - [`OsKeyringVault`]: legacy OS keyring storage, retained for one-time import
//!   and cleanup of entries created by older releases.
//! - [`SessionVault`]: an in-memory store for “this session only”. It never
//!   touches disk.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

mod plaintext;
pub use plaintext::PlaintextFileVault;

use konneva_types::{CredRef, Credentials, ExposeSecret, SafeMsg};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use zeroize::{Zeroize, ZeroizeOnDrop};

pub use konneva_types::KeyringStatus as VaultStatus;

pub const DEFAULT_SERVICE: &str = "dev.konneva.credentials";

/// A safe, UI-ready snapshot for the keyring doctor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyringDiagnostics {
    pub backend: &'static str,
    pub status: VaultStatus,
    pub dbus_name: Option<&'static str>,
    pub detail: Option<SafeMsg>,
}

impl KeyringDiagnostics {
    pub fn new(backend: &'static str, status: VaultStatus) -> Self {
        Self {
            backend,
            status,
            dbus_name: None,
            detail: None,
        }
    }

    pub fn ok(&self) -> bool {
        matches!(self.status, VaultStatus::Ok)
    }
}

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

    /// Cheap diagnostics for the UI. Implementations may run a self-test.
    fn diagnostics(&self) -> KeyringDiagnostics {
        KeyringDiagnostics::new(self.backend_name(), self.status())
    }

    /// Re-select the explicit store and probe it again. The UI exposes this as
    /// a manual "Retry keyring" action; it must never be called in a loop.
    fn retry(&self) -> KeyringDiagnostics {
        self.diagnostics()
    }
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

pub(crate) fn sentinel_ref() -> Result<CredRef, VaultError> {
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
        // The Secret Service store auto-unlocks a locked collection, which can
        // pop a desktop prompt. Check the default collection first so a locked
        // keyring becomes a typed status instead of a surprise prompt.
        check_secret_service_lock()?;
        keyring_core::Entry::new(&self.service, credential_ref.as_str()).map_err(keyring_error)
    }

    /// Run a real round-trip and report the backend details for the doctor.
    pub fn diagnose(&self) -> KeyringDiagnostics {
        let status = self.self_test();
        let detail = match &status {
            VaultStatus::Error(message) => Some(message.clone()),
            _ => None,
        };
        KeyringDiagnostics {
            backend: self.backend,
            status,
            dbus_name: dbus_name(),
            detail,
        }
    }

    /// Reinstall the explicit platform store, then run a self-test.
    pub fn retry(&self) -> KeyringDiagnostics {
        match install_platform_store() {
            Ok(backend) => {
                let status = self.self_test();
                let detail = match &status {
                    VaultStatus::Error(message) => Some(message.clone()),
                    _ => None,
                };
                KeyringDiagnostics {
                    backend,
                    status,
                    dbus_name: dbus_name(),
                    detail,
                }
            }
            Err(error) => KeyringDiagnostics {
                backend: self.backend,
                status: error.status(),
                dbus_name: dbus_name(),
                detail: Some(SafeMsg::new(error.to_string())),
            },
        }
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

    fn diagnostics(&self) -> KeyringDiagnostics {
        self.diagnose()
    }

    fn retry(&self) -> KeyringDiagnostics {
        OsKeyringVault::retry(self)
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

#[cfg(target_os = "linux")]
fn dbus_name() -> Option<&'static str> {
    Some("org.freedesktop.secrets")
}

#[cfg(not(target_os = "linux"))]
fn dbus_name() -> Option<&'static str> {
    None
}

#[cfg(target_os = "linux")]
fn check_secret_service_lock() -> Result<(), VaultError> {
    use zbus::blocking::{Connection, Proxy};
    use zbus::zvariant::OwnedObjectPath;

    let connection = Connection::session().map_err(|_| VaultError::Unavailable)?;
    let service = Proxy::new(
        &connection,
        "org.freedesktop.secrets",
        "/org/freedesktop/secrets",
        "org.freedesktop.Secret.Service",
    )
    .map_err(|_| VaultError::Unavailable)?;

    let collection: OwnedObjectPath = service
        .call("ReadAlias", &("default",))
        .map_err(|_| VaultError::Unavailable)?;

    if collection.as_str() == "/" {
        // No default collection yet; the store may create an unlocked one.
        return Ok(());
    }

    let collection_proxy = Proxy::new(
        &connection,
        "org.freedesktop.secrets",
        collection.as_str(),
        "org.freedesktop.Secret.Collection",
    )
    .map_err(|_| VaultError::Unavailable)?;

    let locked: bool = collection_proxy
        .get_property("Locked")
        .map_err(|_| VaultError::Unavailable)?;

    if locked {
        Err(VaultError::Locked)
    } else {
        Ok(())
    }
}

#[cfg(not(target_os = "linux"))]
fn check_secret_service_lock() -> Result<(), VaultError> {
    Ok(())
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

    fn diagnostics(&self) -> KeyringDiagnostics {
        let status = self.self_test();
        KeyringDiagnostics {
            backend: self.backend_name(),
            status,
            dbus_name: None,
            detail: None,
        }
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

        let diagnostics = vault.diagnostics();
        assert_eq!(diagnostics.backend, "session-memory");
        assert_eq!(diagnostics.status, VaultStatus::Ok);
        assert_eq!(diagnostics.dbus_name, None);
        assert!(diagnostics.ok());
    }

    #[test]
    fn session_vault_source_has_no_disk_io() {
        // Code-review guard: the session fallback must stay memory-only even if
        // someone refactors the rest of the crate.
        let source = include_str!("lib.rs");
        let start = source
            .find("pub struct SessionVault")
            .expect("SessionVault definition exists");
        let end = source[start..]
            .find("#[cfg(test)]")
            .map(|offset| start + offset)
            .unwrap_or(source.len());
        let session_source = &source[start..end];

        for forbidden in ["std::fs", "File::", "OpenOptions", "PathBuf", "tempfile"] {
            assert!(
                !session_source.contains(forbidden),
                "session vault must not use {forbidden}"
            );
        }
    }

    #[test]
    fn keyring_errors_map_to_typed_statuses() {
        let locked = keyring_core::Error::NoStorageAccess(Box::new(std::io::Error::other(
            "collection is locked",
        )));
        assert!(matches!(keyring_error(locked), VaultError::Locked));

        let unavailable = keyring_core::Error::NoDefaultStore;
        assert!(matches!(
            keyring_error(unavailable),
            VaultError::Unavailable
        ));

        let missing = keyring_core::Error::NoEntry;
        assert!(matches!(keyring_error(missing), VaultError::Missing));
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

    #[test]
    #[ignore = "run inside a private D-Bus session without a usable Secret Service"]
    fn os_keyring_missing_or_locked_is_typed() {
        match OsKeyringVault::new_default() {
            Ok(vault) => {
                let diagnostics = vault.diagnose();
                eprintln!("keyring diagnostics: {diagnostics:?}");
                assert!(
                    matches!(
                        diagnostics.status,
                        VaultStatus::Locked | VaultStatus::Unavailable
                    ),
                    "expected Locked/Unavailable, got {diagnostics:?}"
                );
            }
            Err(error) => {
                eprintln!("keyring initialization error: {error:?}");
                assert!(
                    matches!(
                        error.status(),
                        VaultStatus::Locked | VaultStatus::Unavailable
                    ),
                    "expected Locked/Unavailable, got {error:?}"
                );
            }
        }
    }

    #[test]
    #[ignore = "reads a real entry named college from the OS keyring"]
    fn live_college_entry_load() {
        let vault = OsKeyringVault::new_default().expect("OS keyring should initialize");
        let reference = CredRef::new("college").expect("valid credential ref");
        let loaded = vault.load(&reference).expect("load");
        eprintln!("college_entry_present={}", loaded.is_some());
    }

    #[test]
    #[ignore = "run inside a disposable keyring session"]
    fn os_keyring_orphan_seed() {
        let vault = OsKeyringVault::new_default().expect("OS keyring should initialize");
        vault.save(&cred_ref(), &credentials()).expect("seed save");
        let loaded = vault.load(&cred_ref()).expect("load").expect("entry");
        assert_same(&loaded, &credentials());
    }

    #[test]
    #[ignore = "run inside a disposable keyring session after deleting the keyring files"]
    fn os_keyring_orphan_recover() {
        let vault = OsKeyringVault::new_default().expect("OS keyring should initialize");
        let loaded = vault.load(&cred_ref()).expect("load after keyring reset");
        assert!(
            loaded.is_none(),
            "a deleted keyring must not resurrect the old entry"
        );

        vault
            .save(&cred_ref(), &credentials())
            .expect("save into recreated keyring");
        let loaded = vault.load(&cred_ref()).expect("load").expect("entry");
        assert_same(&loaded, &credentials());
        vault.clear(&cred_ref()).expect("clear");
    }
}
