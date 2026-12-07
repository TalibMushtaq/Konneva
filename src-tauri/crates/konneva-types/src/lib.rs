#![forbid(unsafe_code)]

//! Shared value types for Konneva.
//!
//! This crate deliberately contains no OS, UI or network-client code. It is safe
//! to depend on from the pure provider, state and redaction crates.

use std::fmt;
use std::net::Ipv4Addr;
use std::str::FromStr;

use http::HeaderMap;
pub use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Deserializer, Serialize};
use thiserror::Error;
use url::Url;

/// A human-readable message that is safe to log.
///
/// Constructing one is a promise that the text contains no credentials,
/// cookies or other secrets.
#[derive(Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SafeMsg(String);

impl SafeMsg {
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SafeMsg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("SafeMsg").field(&self.0).finish()
    }
}

impl fmt::Display for SafeMsg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for SafeMsg {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<String> for SafeMsg {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum IdError {
    #[error("identifier must not be empty")]
    Empty,
    #[error("identifier is too long")]
    TooLong,
    #[error("identifier contains invalid characters")]
    Invalid,
}

/// Stable provider identifier, for example `sophos`.
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct ProviderId(String);

impl ProviderId {
    pub fn new(value: impl Into<String>) -> Result<Self, IdError> {
        let value = value.into();
        if value.is_empty() {
            return Err(IdError::Empty);
        }
        if value.len() > 64 {
            return Err(IdError::TooLong);
        }
        if !value
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
        {
            return Err(IdError::Invalid);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for ProviderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ProviderId").field(&self.0).finish()
    }
}

impl fmt::Display for ProviderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for ProviderId {
    type Err = IdError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

impl<'de> Deserialize<'de> for ProviderId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Self::new(value).map_err(serde::de::Error::custom)
    }
}

/// Stable reference to a credential entry in the vault.
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct CredRef(String);

impl CredRef {
    pub fn new(value: impl Into<String>) -> Result<Self, IdError> {
        let value = value.into();
        if value.is_empty() {
            return Err(IdError::Empty);
        }
        if value.len() > 128 {
            return Err(IdError::TooLong);
        }
        if !value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ':' | '@'))
        {
            return Err(IdError::Invalid);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for CredRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("CredRef").field(&self.0).finish()
    }
}

impl fmt::Display for CredRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for CredRef {
    type Err = IdError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

impl<'de> Deserialize<'de> for CredRef {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Self::new(value).map_err(serde::de::Error::custom)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsSchema {
    pub fields: Vec<FieldSchema>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldSchema {
    pub key: String,
    pub label: String,
    pub kind: FieldKind,
    pub required: bool,
    #[serde(default)]
    pub default: Option<serde_json::Value>,
    #[serde(default)]
    pub help: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FieldKind {
    Text,
    Password,
    Number,
    Boolean,
    Select(Vec<SelectOption>),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectOption {
    pub value: String,
    pub label: String,
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ConfigError {
    #[error("missing configuration key: {0}")]
    Missing(String),
    #[error("invalid configuration key {key}: {reason}")]
    Invalid { key: String, reason: String },
    #[error("unsafe configuration: {0}")]
    Unsafe(String),
}

/// Provider-specific configuration.
///
/// Providers validate their own keys. Generic code only stores and forwards it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ProviderConfig(pub serde_json::Map<String, serde_json::Value>);

impl ProviderConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, key: &str) -> Option<&serde_json::Value> {
        self.0.get(key)
    }

    pub fn get_str(&self, key: &str) -> Option<&str> {
        self.0.get(key).and_then(serde_json::Value::as_str)
    }

    pub fn require_str(&self, key: &str) -> Result<&str, ConfigError> {
        self.get_str(key)
            .ok_or_else(|| ConfigError::Missing(key.to_string()))
    }

    pub fn get_u16(&self, key: &str) -> Option<u16> {
        self.0
            .get(key)
            .and_then(serde_json::Value::as_u64)
            .and_then(|value| u16::try_from(value).ok())
    }

    pub fn require_u16(&self, key: &str) -> Result<u16, ConfigError> {
        let value = self
            .0
            .get(key)
            .ok_or_else(|| ConfigError::Missing(key.to_string()))?;
        let number = value.as_u64().ok_or_else(|| ConfigError::Invalid {
            key: key.to_string(),
            reason: "expected an unsigned integer".to_string(),
        })?;
        u16::try_from(number).map_err(|_| ConfigError::Invalid {
            key: key.to_string(),
            reason: "out of range for a port/number".to_string(),
        })
    }

    pub fn get_bool(&self, key: &str) -> Option<bool> {
        self.0.get(key).and_then(serde_json::Value::as_bool)
    }

    pub fn require_bool(&self, key: &str) -> Result<bool, ConfigError> {
        self.get_bool(key)
            .ok_or_else(|| ConfigError::Missing(key.to_string()))
    }
}

/// A saved network profile.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub ssid: String,
    pub provider: ProviderId,
    pub provider_config: ProviderConfig,
    pub credential_ref: CredRef,
    #[serde(default = "default_recheck_seconds")]
    pub recheck_seconds: u64,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_recheck_seconds() -> u64 {
    300
}

fn default_true() -> bool {
    true
}

impl Profile {
    pub fn matches_ssid(&self, ssid: &str) -> bool {
        self.enabled && ssid_matches(&self.ssid, ssid)
    }
}

/// Campus networks frequently expose the same AP under band-suffixed names
/// ("Alvas WiFi", "Alvas WiFi 5G (T)"). Match the base name so users do not
/// have to edit the profile after every reconnect, while still refusing a
/// genuinely different SSID.
pub fn ssid_matches(configured: &str, current: &str) -> bool {
    if configured.trim().eq_ignore_ascii_case(current.trim()) {
        return true;
    }

    let expected = ssid_base(configured);
    let actual = ssid_base(current);
    !expected.is_empty() && expected == actual && expected.len() >= 4
}

fn ssid_base(value: &str) -> String {
    let mut text = value.trim().to_lowercase();
    if let Some(start) = text.rfind('(')
        && text.ends_with(')')
    {
        text.truncate(start);
    }
    text = text
        .replace("2.4 ghz", "2.4g")
        .replace("5 ghz", "5g")
        .replace("2.4ghz", "2.4g")
        .replace("5ghz", "5g");

    let mut tokens: Vec<&str> = text
        .split(|character: char| !character.is_alphanumeric() && character != '.')
        .filter(|token| !token.is_empty())
        .collect();

    // Only strip trailing band markers. Interior words are left intact so
    // "Cafe 5" and "Cafe" are not treated as the same network.
    while tokens
        .last()
        .is_some_and(|token| matches!(*token, "5g" | "2g" | "2.4g" | "ghz"))
    {
        tokens.pop();
    }

    tokens.join(" ")
}

#[cfg(test)]
mod ssid_tests {
    use super::ssid_matches;

    #[test]
    fn band_suffixes_match_the_base_network() {
        assert!(ssid_matches("Alvas WiFi", "Alvas WiFi 5G (T)"));
        assert!(ssid_matches("Alvas WiFi", "Alvas WiFi 2.4G"));
        assert!(ssid_matches("Alvas WiFi", "Alvas WiFi 5 GHz"));
        assert!(ssid_matches("alvas wifi", "ALVAS WIFI"));
    }

    #[test]
    fn different_networks_do_not_match() {
        assert!(!ssid_matches("Alvas WiFi", "Alvas Guest"));
        assert!(!ssid_matches("Cafe", "Cafe 5"));
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyringStatus {
    #[default]
    Ok,
    Locked,
    Unavailable,
    Error(SafeMsg),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeClass {
    Internet,
    PortalIntercept,
    NoInternet,
    Unknown,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WifiSnapshot {
    pub ssid: Option<String>,
    pub ipv4: Option<Ipv4Addr>,
    pub gateway: Option<Ipv4Addr>,
    pub interface: String,
    pub is_default_route: bool,
    /// A VPN/WireGuard tunnel is active. Konneva refuses to send credentials
    /// through an unexpected path instead of trying to bypass the tunnel.
    #[serde(default)]
    pub vpn_active: bool,
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum HttpError {
    #[error("request timed out")]
    Timeout,
    #[error("connection failed")]
    Connect,
    #[error("DNS resolution failed")]
    Dns,
    #[error("TLS validation failed")]
    Tls,
    #[error("response exceeded the size limit")]
    TooLarge,
    #[error("blocked by the credential guard: {0}")]
    Blocked(SafeMsg),
    #[error("invalid URL: {0}")]
    InvalidUrl(SafeMsg),
    #[error("HTTP error: {0}")]
    Other(SafeMsg),
}

#[derive(Clone, Debug)]
pub struct ProbeObservation {
    pub requested_url: Url,
    pub final_url: Url,
    pub status: u16,
    pub headers: HeaderMap,
    pub body_excerpt: Vec<u8>,
    pub elapsed_ms: u64,
}

impl ProbeObservation {
    pub fn body_text(&self) -> std::borrow::Cow<'_, str> {
        String::from_utf8_lossy(&self.body_excerpt)
    }
}

#[derive(Clone, Debug)]
pub struct HttpObservation {
    pub final_url: Url,
    pub status: u16,
    pub headers: HeaderMap,
    pub body: Vec<u8>,
    pub elapsed_ms: u64,
}

impl HttpObservation {
    pub fn body_text(&self) -> std::borrow::Cow<'_, str> {
        String::from_utf8_lossy(&self.body)
    }
}

/// A form body whose values are secret by default.
///
/// The HTTP layer serializes this directly; callers should not build a URL
/// query string from it.
#[derive(Clone, Default)]
pub struct SecretForm {
    fields: Vec<(String, SecretString)>,
}

impl SecretForm {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push_secret(&mut self, name: impl Into<String>, value: SecretString) {
        self.fields.push((name.into(), value));
    }

    pub fn push_public(&mut self, name: impl Into<String>, value: impl Into<String>) {
        self.fields
            .push((name.into(), SecretString::from(value.into())));
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &SecretString)> {
        self.fields
            .iter()
            .map(|(name, value)| (name.as_str(), value))
    }

    pub fn len(&self) -> usize {
        self.fields.len()
    }

    pub fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }
}

impl fmt::Debug for SecretForm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SecretForm")
            .field("fields", &format_args!("{} redacted", self.fields.len()))
            .finish()
    }
}

#[derive(Clone)]
pub struct Credentials {
    pub username: SecretString,
    pub password: SecretString,
}

impl Credentials {
    pub fn new(username: impl Into<String>, password: impl Into<String>) -> Self {
        Self {
            username: SecretString::from(username.into()),
            password: SecretString::from(password.into()),
        }
    }
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Credentials(<redacted>)")
    }
}

impl fmt::Display for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<redacted>")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credentials_are_redacted_in_debug_and_display() {
        let credentials = Credentials::new("student@example.edu", "correct-horse-battery");
        let debug = format!("{credentials:?}");
        let display = format!("{credentials}");
        assert!(!debug.contains("student"));
        assert!(!debug.contains("correct-horse"));
        assert!(!display.contains("correct-horse"));
        assert_eq!(display, "<redacted>");
    }

    #[test]
    fn provider_id_rejects_uppercase_and_spaces() {
        assert!(ProviderId::new("sophos").is_ok());
        assert!(ProviderId::new("Sophos").is_err());
        assert!(ProviderId::new("two words").is_err());
        assert!(ProviderId::new("").is_err());
    }

    #[test]
    fn provider_config_requires_typed_keys() {
        let mut map = serde_json::Map::new();
        map.insert("portalPort".to_string(), serde_json::json!(8090));
        map.insert("portalHost".to_string(), serde_json::json!("192.0.2.1"));
        let config = ProviderConfig(map);

        assert_eq!(config.require_u16("portalPort").unwrap(), 8090);
        assert_eq!(config.require_str("portalHost").unwrap(), "192.0.2.1");
        assert!(config.require_str("missing").is_err());
    }

    #[test]
    fn profile_deserializes_and_matches_ssid() {
        let json = r#"{
            "id": "college",
            "name": "College Wi-Fi",
            "ssid": "COLLEGE_SSID",
            "provider": "sophos",
            "providerConfig": { "portalHost": "192.0.2.1", "portalPort": 8090 },
            "credentialRef": "college",
            "recheckSeconds": 60,
            "enabled": true
        }"#;

        // The field names are snake_case in Rust; accept the canonical JSON names.
        let profile: Profile = serde_json::from_str(json).expect("profile should deserialize");
        assert!(profile.matches_ssid("COLLEGE_SSID"));
        assert!(!profile.matches_ssid("OTHER"));
    }

    #[test]
    fn wifi_snapshot_defaults_vpn_to_false_for_old_configs() {
        let json = r#"{
            "ssid": "COLLEGE_SSID",
            "ipv4": "192.0.2.10",
            "gateway": "192.0.2.1",
            "interface": "wlan0",
            "is_default_route": true
        }"#;
        let snapshot: WifiSnapshot =
            serde_json::from_str(json).expect("snapshot should deserialize");
        assert!(!snapshot.vpn_active);
    }

    #[test]
    fn secret_form_debug_does_not_reveal_values() {
        let mut form = SecretForm::new();
        form.push_public("mode", "191");
        form.push_secret("password", SecretString::from("hunter2"));
        let debug = format!("{form:?}");
        assert!(!debug.contains("hunter2"));
        assert!(debug.contains("2 redacted"));
    }
}
