//! Tray icon, menu and state icon updates.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use konneva_state::Event;
use konneva_vault::CredentialVault;

use crate::autostart::Autostart;
use crate::config::{AppConfig, ConfigStore};
use crate::registry::ProviderRegistry;
use crate::status::StatusSnapshot;
use crate::supervisor::SupervisorHandle;

pub struct Runtime {
    pub config: Arc<tokio::sync::RwLock<AppConfig>>,
    pub config_store: ConfigStore,
    pub registry: Arc<ProviderRegistry>,
    pub vault: Arc<dyn CredentialVault>,
    pub status: Arc<std::sync::RwLock<StatusSnapshot>>,
    pub supervisor: Arc<SupervisorHandle>,
    pub autostart: Autostart,
    pub log_path: PathBuf,
    pub tray_available: Arc<AtomicBool>,
}

impl Runtime {
    pub fn send(&self, event: Event) {
        self.supervisor.send(event);
    }

    pub fn tray_available(&self) -> bool {
        self.tray_available.load(Ordering::Acquire)
    }

    pub async fn shutdown(&self) {
        self.supervisor.shutdown().await;
    }
}
