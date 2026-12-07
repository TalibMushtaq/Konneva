//! Compiled-in provider registry. There is no dynamic provider loading.

use std::sync::Arc;

use konneva_provider_api::{Capabilities, PortalProvider, SettingsSchema};
use konneva_provider_sophos::SophosProvider;
use konneva_types::ProviderId;
use serde::Serialize;

#[derive(Clone)]
pub struct ProviderRegistry {
    providers: Vec<Arc<dyn PortalProvider>>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderInfo {
    pub id: String,
    pub display_name: String,
    pub capabilities: CapabilitiesInfo,
    pub settings_schema: SettingsSchema,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CapabilitiesInfo {
    pub supports_logout: bool,
    pub reports_session_expiry: bool,
    pub reports_session_limit: bool,
    pub needs_extra_fields: bool,
    pub uses_https: bool,
}

impl From<Capabilities> for CapabilitiesInfo {
    fn from(value: Capabilities) -> Self {
        Self {
            supports_logout: value.supports_logout,
            reports_session_expiry: value.reports_session_expiry,
            reports_session_limit: value.reports_session_limit,
            needs_extra_fields: value.needs_extra_fields,
            uses_https: value.uses_https,
        }
    }
}

impl Default for ProviderRegistry {
    fn default() -> Self {
        Self {
            providers: vec![Arc::new(SophosProvider)],
        }
    }
}

impl ProviderRegistry {
    pub fn get(&self, id: &ProviderId) -> Option<Arc<dyn PortalProvider>> {
        self.providers
            .iter()
            .find(|provider| provider.id() == *id)
            .cloned()
    }

    pub fn ids(&self) -> Vec<ProviderId> {
        self.providers
            .iter()
            .map(|provider| provider.id())
            .collect()
    }

    pub fn list(&self) -> Vec<ProviderInfo> {
        self.providers
            .iter()
            .map(|provider| ProviderInfo {
                id: provider.id().as_str().to_string(),
                display_name: provider.display_name().to_string(),
                capabilities: provider.capabilities().into(),
                settings_schema: provider.settings_schema(),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_contains_exactly_the_compiled_sophos_provider() {
        let registry = ProviderRegistry::default();
        let ids = registry.ids();
        assert_eq!(ids.len(), 1);
        assert_eq!(ids[0].as_str(), "sophos");

        let info = registry.list();
        assert_eq!(info[0].id, "sophos");
        assert!(!info[0].settings_schema.fields.is_empty());
    }

    #[test]
    fn unknown_provider_is_absent() {
        let registry = ProviderRegistry::default();
        let missing = ProviderId::new("fortinet").expect("id");
        assert!(registry.get(&missing).is_none());
    }
}
