//! Plaintext credential storage requested for the shared campus account.
//!
//! The password is intentionally stored as readable JSON so users do not need
//! an OS keyring unlock. File permissions still limit access to the local user.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use konneva_types::{CredRef, Credentials, ExposeSecret, SafeMsg};
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::{CredentialVault, KeyringDiagnostics, VaultError, VaultStatus, sentinel_ref};

const STORE_VERSION: u32 = 1;
const DETAIL: &str = "credentials are stored unencrypted on this device";

#[derive(Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
struct StoredCredentials {
    username: String,
    password: String,
}

#[derive(Serialize, Deserialize)]
struct PlaintextStore {
    version: u32,
    credentials: BTreeMap<String, StoredCredentials>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    cleared: BTreeSet<String>,
}

impl Default for PlaintextStore {
    fn default() -> Self {
        Self {
            version: STORE_VERSION,
            credentials: BTreeMap::new(),
            cleared: BTreeSet::new(),
        }
    }
}

/// A JSON file-backed vault. Writes are atomic and verified by read-back.
pub struct PlaintextFileVault {
    path: PathBuf,
    lock: Mutex<()>,
}

impl PlaintextFileVault {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            lock: Mutex::new(()),
        }
    }

    /// A clear remains authoritative even if the legacy keyring was locked.
    pub fn needs_legacy_import(&self, credential_ref: &CredRef) -> Result<bool, VaultError> {
        let _guard = self.lock()?;
        let store = self.read_store()?;
        let reference = credential_ref.as_str();
        Ok(!store.credentials.contains_key(reference) && !store.cleared.contains(reference))
    }

    #[cfg(test)]
    pub fn path(&self) -> &Path {
        &self.path
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, ()>, VaultError> {
        self.lock
            .lock()
            .map_err(|_| VaultError::Backend(SafeMsg::new("credential file lock poisoned")))
    }

    fn read_store(&self) -> Result<PlaintextStore, VaultError> {
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => Zeroizing::new(bytes),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(PlaintextStore::default());
            }
            Err(_) => {
                return Err(VaultError::Backend(SafeMsg::new(
                    "could not read the credential file",
                )));
            }
        };

        let store: PlaintextStore =
            serde_json::from_slice(&bytes).map_err(|_| VaultError::InvalidData)?;
        if store.version != STORE_VERSION {
            return Err(VaultError::InvalidData);
        }
        Ok(store)
    }

    fn write_store(&self, store: &PlaintextStore) -> Result<(), VaultError> {
        if let Some(parent) = self.path.parent() {
            ensure_private_dir(parent)?;
        }

        let bytes =
            Zeroizing::new(serde_json::to_vec_pretty(store).map_err(|_| VaultError::InvalidData)?);
        let temp = self
            .path
            .with_extension(format!("{}.tmp", sentinel_ref()?.as_str()));
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options
            .open(&temp)
            .map_err(|_| VaultError::Backend(SafeMsg::new("could not write credentials")))?;
        let written = file.write_all(&bytes).and_then(|()| file.sync_all());
        drop(file);
        // Rename replaces the published file on both Windows and Unix.
        if written
            .and_then(|()| fs::rename(&temp, &self.path))
            .is_err()
        {
            let _ = fs::remove_file(&temp);
            return Err(VaultError::Backend(SafeMsg::new(
                "could not replace credentials",
            )));
        }
        #[cfg(unix)]
        if let Some(parent) = self.path.parent() {
            // A successful clear must survive a crash even when deleting the
            // legacy keyring copy has to wait for another launch.
            sync_dir(parent)?;
        }
        Ok(())
    }

    fn clear_entry(
        &self,
        credential_ref: &CredRef,
        suppress_import: bool,
    ) -> Result<(), VaultError> {
        let _guard = self.lock()?;
        let mut store = self.read_store()?;
        let reference = credential_ref.as_str();
        let removed = store.credentials.remove(reference).is_some();
        let recorded = suppress_import && store.cleared.insert(reference.to_string());
        if removed || recorded {
            self.write_store(&store)?;
        }
        Ok(())
    }
}

fn ensure_private_dir(path: &Path) -> Result<(), VaultError> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    #[cfg(unix)]
    let newly_created = !path.exists();
    builder
        .create(path)
        .map_err(|_| VaultError::Backend(SafeMsg::new("could not create credential directory")))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).map_err(|_| {
            VaultError::Backend(SafeMsg::new("could not protect credential directory"))
        })?;
        if newly_created && let Some(parent) = path.parent() {
            sync_dir(parent)?;
        }
    }
    Ok(())
}

#[cfg(unix)]
fn sync_dir(path: &Path) -> Result<(), VaultError> {
    fs::File::open(path)
        .and_then(|directory| directory.sync_all())
        .map_err(|_| VaultError::Backend(SafeMsg::new("could not sync credential directory")))
}

impl CredentialVault for PlaintextFileVault {
    fn backend_name(&self) -> &'static str {
        "plaintext-file"
    }

    fn status(&self) -> VaultStatus {
        VaultStatus::Ok
    }

    fn self_test(&self) -> VaultStatus {
        let Ok(sentinel) = sentinel_ref() else {
            return VaultStatus::Error(SafeMsg::new("could not create a credential self-test"));
        };
        let credentials = Credentials::new("selftest", "selftest");
        if let Err(error) = self.save(&sentinel, &credentials) {
            return error.status();
        }
        let result = match self.load(&sentinel) {
            Ok(Some(loaded))
                if loaded.username.expose_secret() == "selftest"
                    && loaded.password.expose_secret() == "selftest" =>
            {
                VaultStatus::Ok
            }
            Ok(Some(_)) => VaultStatus::Error(SafeMsg::new("credential self-test mismatch")),
            Ok(None) => VaultStatus::Error(SafeMsg::new("credential self-test lost its entry")),
            Err(error) => error.status(),
        };
        if let Err(error) = self.clear_entry(&sentinel, false) {
            return error.status();
        }
        result
    }

    fn load(&self, credential_ref: &CredRef) -> Result<Option<Credentials>, VaultError> {
        let _guard = self.lock()?;
        let store = self.read_store()?;
        Ok(store
            .credentials
            .get(credential_ref.as_str())
            .map(|stored| Credentials::new(stored.username.clone(), stored.password.clone())))
    }

    fn save(&self, credential_ref: &CredRef, credentials: &Credentials) -> Result<(), VaultError> {
        let _guard = self.lock()?;
        let mut store = self.read_store()?;
        store.credentials.insert(
            credential_ref.as_str().to_string(),
            StoredCredentials {
                username: credentials.username.expose_secret().to_string(),
                password: credentials.password.expose_secret().to_string(),
            },
        );
        self.write_store(&store)?;

        let loaded = self.read_store()?;
        let saved = loaded
            .credentials
            .get(credential_ref.as_str())
            .ok_or(VaultError::ReadBackFailed)?;
        let matches = saved.username == credentials.username.expose_secret()
            && saved.password == credentials.password.expose_secret();
        if !matches {
            return Err(VaultError::ReadBackFailed);
        }
        Ok(())
    }

    fn clear(&self, credential_ref: &CredRef) -> Result<(), VaultError> {
        self.clear_entry(credential_ref, true)
    }

    fn diagnostics(&self) -> KeyringDiagnostics {
        KeyringDiagnostics {
            backend: self.backend_name(),
            status: VaultStatus::Ok,
            dbus_name: None,
            detail: Some(SafeMsg::new(DETAIL)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path() -> (PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!(
            "konneva-plaintext-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        let path = dir.join("credentials.json");
        (dir, path)
    }

    #[test]
    fn stores_the_password_as_plaintext_and_round_trips() {
        let (dir, path) = temp_path();
        let vault = PlaintextFileVault::new(&path);
        let reference = CredRef::new("college").expect("ref");
        let credentials = Credentials::new("student", "hunter2");

        vault.save(&reference, &credentials).expect("save");
        let raw = fs::read_to_string(vault.path()).expect("read file");
        assert!(raw.contains("hunter2"), "password must be plaintext");

        let loaded = vault.load(&reference).expect("load").expect("entry");
        assert_eq!(loaded.username.expose_secret(), "student");
        assert_eq!(loaded.password.expose_secret(), "hunter2");
        vault.clear(&reference).expect("clear");
        assert!(vault.load(&reference).expect("load").is_none());
        let _ = fs::remove_dir_all(dir);
    }

    #[cfg(unix)]
    #[test]
    fn permissions_are_private() {
        use std::os::unix::fs::PermissionsExt;

        let (dir, path) = temp_path();
        let vault = PlaintextFileVault::new(&path);
        vault
            .save(
                &CredRef::new("college").expect("ref"),
                &Credentials::new("student", "hunter2"),
            )
            .expect("save");
        let file_mode = fs::metadata(vault.path())
            .expect("metadata")
            .permissions()
            .mode()
            & 0o777;
        let dir_mode = fs::metadata(&dir).expect("metadata").permissions().mode() & 0o777;
        assert_eq!(file_mode, 0o600);
        assert_eq!(dir_mode, 0o700);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn corrupt_file_is_an_error_without_leaking_content() {
        let (dir, path) = temp_path();
        fs::create_dir_all(&dir).expect("dir");
        fs::write(&path, b"{not json").expect("write");
        let vault = PlaintextFileVault::new(&path);
        let error = vault
            .load(&CredRef::new("college").expect("ref"))
            .expect_err("corrupt file");
        assert!(matches!(error, VaultError::InvalidData));
        assert!(!error.to_string().contains("{not json"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_cleared_reference_is_recorded_even_without_a_plaintext_entry() {
        let (dir, path) = temp_path();
        let vault = PlaintextFileVault::new(&path);
        let reference = CredRef::new("college").expect("ref");
        assert!(vault.needs_legacy_import(&reference).unwrap());
        vault.clear(&reference).expect("clear");

        let contents = fs::read_to_string(&path).expect("clear recorded on disk");
        let stored: serde_json::Value = serde_json::from_str(&contents).expect("valid JSON");
        assert_eq!(stored["cleared"], serde_json::json!(["college"]));
        let reopened = PlaintextFileVault::new(path);
        assert!(!reopened.needs_legacy_import(&reference).unwrap());
        assert!(reopened.load(&reference).unwrap().is_none());
        assert!(
            reopened
                .needs_legacy_import(&CredRef::new("other").unwrap())
                .unwrap()
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn replacing_credentials_does_not_reuse_a_stale_temporary_file() {
        let (dir, path) = temp_path();
        let vault = PlaintextFileVault::new(&path);
        let reference = CredRef::new("college").expect("ref");
        vault
            .save(&reference, &Credentials::new("student", "first"))
            .unwrap();
        let stale = path.with_extension("json.tmp");
        fs::write(&stale, b"stale").unwrap();
        vault
            .save(&reference, &Credentials::new("student", "second"))
            .unwrap();

        assert_eq!(fs::read(&stale).unwrap(), b"stale");
        let loaded = PlaintextFileVault::new(path)
            .load(&reference)
            .unwrap()
            .unwrap();
        assert_eq!(loaded.password.expose_secret(), "second");
        let _ = fs::remove_dir_all(dir);
    }
}
