//! Config file loading, validation, atomic saves and corrupt-file recovery.
//!
//! Credentials never live here. The config only holds profiles, provider
//! settings and UI preferences.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use konneva_types::{Profile, SafeMsg};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use url::Url;

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

pub const CONFIG_VERSION: u32 = 2;
pub const MIN_RECHECK_SECONDS: u64 = 30;

/// 128 random bits, hex-encoded. This is an installation counter, not an
/// identity: it is never derived from hardware, accounts or the network.
pub fn generate_install_id() -> String {
    format!("{:016x}{:016x}", fastrand::u64(..), fastrand::u64(..))
}

fn ensure_private_dir(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path)?;
    #[cfg(unix)]
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    Ok(())
}

fn make_private(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub start_at_login: bool,
    pub start_minimized: bool,
    pub notifications: bool,
    pub log_level: String,
    pub redact_ssid: bool,
    pub recheck_seconds: u64,
    pub probe_endpoints: Vec<String>,
    /// Anonymous presence is on by default and can be disabled in Settings.
    pub share_presence: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            start_at_login: false,
            start_minimized: true,
            notifications: true,
            log_level: "info".to_string(),
            redact_ssid: false,
            recheck_seconds: 300,
            share_presence: true,
            probe_endpoints: vec![
                "https://connectivitycheck.gstatic.com/generate_204".to_string(),
                "http://detectportal.firefox.com/success.txt".to_string(),
                "https://www.cloudflare.com/cdn-cgi/trace".to_string(),
            ],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppConfig {
    pub version: u32,
    pub profiles: Vec<Profile>,
    pub settings: Settings,
    /// Random, non-secret identifier used only for anonymous user counts.
    #[serde(default)]
    pub install_id: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: CONFIG_VERSION,
            profiles: Vec::new(),
            settings: Settings::default(),
            install_id: String::new(),
        }
    }
}

impl AppConfig {
    /// Validate the parts the app can check without a provider registry.
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.version == 0 || self.version > CONFIG_VERSION {
            return Err(ConfigError::UnsupportedVersion(self.version));
        }
        if self.settings.recheck_seconds < MIN_RECHECK_SECONDS {
            return Err(ConfigError::Invalid(
                "recheckSeconds must be at least 30".to_string(),
            ));
        }
        if !matches!(
            self.settings.log_level.as_str(),
            "error" | "warn" | "info" | "debug" | "trace"
        ) {
            return Err(ConfigError::Invalid(
                "logLevel must be error, warn, info, debug or trace".to_string(),
            ));
        }
        if self.settings.probe_endpoints.len() < 2 {
            return Err(ConfigError::Invalid(
                "at least two probe endpoints are required".to_string(),
            ));
        }
        for endpoint in &self.settings.probe_endpoints {
            let url = Url::parse(endpoint)
                .map_err(|_| ConfigError::Invalid(format!("invalid probe endpoint: {endpoint}")))?;
            if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
                return Err(ConfigError::Invalid(format!(
                    "probe endpoint must be an http(s) URL with a host: {endpoint}"
                )));
            }
        }

        let mut ids = std::collections::HashSet::new();
        for profile in &self.profiles {
            if profile.id.trim().is_empty() {
                return Err(ConfigError::Invalid("profile id is empty".to_string()));
            }
            if !ids.insert(profile.id.as_str()) {
                return Err(ConfigError::Invalid(format!(
                    "duplicate profile id: {}",
                    profile.id
                )));
            }
            if profile.ssid.trim().is_empty() {
                return Err(ConfigError::Invalid(format!(
                    "profile {} has an empty SSID",
                    profile.id
                )));
            }
            if profile.recheck_seconds < MIN_RECHECK_SECONDS {
                return Err(ConfigError::Invalid(format!(
                    "profile {} recheckSeconds must be at least 30",
                    profile.id
                )));
            }
        }

        Ok(())
    }
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("config I/O failed: {0}")]
    Io(#[from] io::Error),
    #[error("config JSON is invalid: {0}")]
    Json(#[from] serde_json::Error),
    #[error("unsupported config version {0}")]
    UnsupportedVersion(u32),
    #[error("invalid config: {0}")]
    Invalid(String),
}

#[derive(Clone, Debug)]
pub struct LoadedConfig {
    pub config: AppConfig,
    pub warning: Option<SafeMsg>,
}

/// Upgrade older configs without touching custom intervals.
///
/// v1 used 60 seconds as its default. Keep 30/120/etc. untouched, but move the
/// old default to the new 300-second default.
fn migrate(mut config: AppConfig) -> AppConfig {
    if config.version == 1 {
        if config.settings.recheck_seconds == 60 {
            config.settings.recheck_seconds = 300;
        }
        for profile in &mut config.profiles {
            if profile.recheck_seconds == 60 {
                profile.recheck_seconds = 300;
            }
        }
        config.version = CONFIG_VERSION;
    }
    config
}

#[derive(Clone, Debug)]
pub struct ConfigStore {
    path: PathBuf,
}

impl ConfigStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    #[cfg(test)]
    pub fn path(&self) -> &std::path::Path {
        &self.path
    }

    pub fn load(&self) -> LoadedConfig {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return LoadedConfig {
                    config: AppConfig::default(),
                    warning: None,
                };
            }
            Err(error) => {
                return LoadedConfig {
                    config: AppConfig::default(),
                    warning: Some(SafeMsg::new(format!(
                        "could not read config: {error}; using defaults"
                    ))),
                };
            }
        };

        match serde_json::from_str::<AppConfig>(&text) {
            Ok(config) => {
                let config = migrate(config);
                match config.validate() {
                    Ok(()) => LoadedConfig {
                        config,
                        warning: None,
                    },
                    Err(error) => self.backup_and_default(&error.to_string()),
                }
            }
            Err(error) => self.backup_and_default(&error.to_string()),
        }
    }

    fn backup_and_default(&self, reason: &str) -> LoadedConfig {
        let backup = self.backup_path();
        let backup_note = match fs::copy(&self.path, &backup) {
            Ok(_) => {
                let _ = make_private(&backup);
                format!("backed up to {}", backup.display())
            }
            Err(error) => format!("backup failed: {error}"),
        };

        LoadedConfig {
            config: AppConfig::default(),
            warning: Some(SafeMsg::new(format!(
                "config was corrupt ({reason}); {backup_note}"
            ))),
        }
    }

    fn backup_path(&self) -> PathBuf {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or(0);
        let mut name = self.path.file_name().unwrap_or_default().to_os_string();
        name.push(format!(".corrupt-{stamp}"));
        self.path.with_file_name(name)
    }

    /// Write a temporary file and rename it into place. On Windows the target
    /// must be removed first because `rename` does not replace an existing file.
    pub fn save(&self, config: &AppConfig) -> Result<(), ConfigError> {
        config.validate()?;
        if let Some(parent) = self.path.parent() {
            ensure_private_dir(parent)?;
        }

        let mut temp = self.path.clone();
        let mut name = temp.file_name().unwrap_or_default().to_os_string();
        name.push(".tmp");
        temp.set_file_name(name);

        let json = serde_json::to_vec_pretty(config)?;
        fs::write(&temp, json)?;
        make_private(&temp)?;

        #[cfg(target_os = "windows")]
        if self.path.exists() {
            fs::remove_file(&self.path)?;
        }

        fs::rename(&temp, &self.path)?;
        make_private(&self.path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use konneva_types::{CredRef, ProviderConfig, ProviderId};

    fn profile(id: &str) -> Profile {
        let mut map = serde_json::Map::new();
        map.insert(
            "portalHost".to_string(),
            serde_json::Value::String("192.0.2.1".to_string()),
        );
        Profile {
            id: id.to_string(),
            name: "College Wi-Fi".to_string(),
            ssid: "COLLEGE_SSID".to_string(),
            provider: ProviderId::new("sophos").expect("provider"),
            provider_config: ProviderConfig(map),
            credential_ref: CredRef::new(id).expect("cred"),
            recheck_seconds: 300,
            enabled: true,
        }
    }

    fn temp_store() -> (ConfigStore, PathBuf) {
        let dir = std::env::temp_dir().join(format!(
            "konneva-config-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        let path = dir.join("config.json");
        (ConfigStore::new(path), dir)
    }

    #[test]
    fn migrates_v1_default_recheck_to_300() {
        let (store, dir) = temp_store();
        let mut legacy_profile = profile("legacy");
        legacy_profile.recheck_seconds = 60;
        let config = AppConfig {
            version: 1,
            profiles: vec![legacy_profile],
            settings: Settings {
                recheck_seconds: 60,
                ..Settings::default()
            },
            install_id: String::new(),
        };
        store.save(&config).expect("save legacy config");

        let loaded = store.load();
        assert_eq!(loaded.config.version, CONFIG_VERSION);
        assert_eq!(loaded.config.settings.recheck_seconds, 300);
        assert_eq!(loaded.config.profiles[0].recheck_seconds, 300);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn missing_config_uses_defaults() {
        let (store, dir) = temp_store();
        let loaded = store.load();
        assert!(loaded.config.profiles.is_empty());
        assert!(loaded.warning.is_none());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn round_trip_and_atomic_temp_cleanup() {
        let (store, dir) = temp_store();
        let mut config = AppConfig::default();
        config.profiles.push(profile("college"));

        store.save(&config).expect("save");
        let loaded = store.load();
        assert_eq!(loaded.config, config);
        assert!(!store.path().with_extension("json.tmp").exists());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn corrupt_config_is_backed_up() {
        let (store, dir) = temp_store();
        fs::create_dir_all(&dir).expect("dir");
        fs::write(store.path(), b"{not json").expect("write");

        let loaded = store.load();
        assert!(loaded.config.profiles.is_empty());
        assert!(loaded.warning.is_some());
        let backups: Vec<_> = fs::read_dir(&dir)
            .expect("read dir")
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().contains(".corrupt-"))
            .collect();
        assert_eq!(backups.len(), 1);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn rejects_short_recheck_and_bad_endpoints() {
        let mut config = AppConfig::default();
        config.settings.recheck_seconds = 5;
        assert!(config.validate().is_err());

        let mut config = AppConfig::default();
        config.settings.probe_endpoints = vec!["ftp://example.com/x".to_string()];
        assert!(config.validate().is_err());
    }

    #[cfg(unix)]
    #[test]
    fn config_file_and_directory_are_private() {
        let (store, dir) = temp_store();
        let mut config = AppConfig::default();
        config.profiles.push(profile("college"));
        store.save(&config).expect("save");

        let file_mode = fs::metadata(store.path())
            .expect("metadata")
            .permissions()
            .mode()
            & 0o777;
        let dir_mode = fs::metadata(&dir).expect("metadata").permissions().mode() & 0o777;
        assert_eq!(file_mode, 0o600);
        assert_eq!(dir_mode, 0o700);
        let _ = fs::remove_dir_all(dir);
    }
}
