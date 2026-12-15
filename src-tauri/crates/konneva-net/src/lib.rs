#![forbid(unsafe_code)]

//! Guarded HTTP client for credential-bearing portal requests.
//!
//! This is the only HTTP implementation a provider should ever see. It refuses
//! redirects, proxies, public HTTP hosts, non-allowlisted schemes/hosts/ports/
//! paths, URL userinfo, and credential-bearing query strings. It binds the
//! client to the Wi-Fi IPv4 address and caps the response size.

use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use konneva_provider_api::{GuardRules, PortalHttp};
use konneva_types::{ExposeSecret, HttpError, HttpObservation, SafeMsg, SecretForm, WifiSnapshot};
use reqwest::Method;
use reqwest::redirect::Policy;
use thiserror::Error;
use tokio::io::AsyncBufReadExt;
use tokio::net::TcpSocket;
use tokio::process::Command;
use url::{Host, Url};

#[cfg(target_os = "linux")]
pub mod nm_dbus;
pub mod presence;
pub mod probe;
#[cfg(target_os = "linux")]
pub use nm_dbus::NetworkManagerDbusMonitor;
pub use presence::send_presence;
pub use probe::{
    ProbeClient, ProbeConfig, ProbeEndpoint, ProbeError, ProbeReport, default_endpoints,
};

#[derive(Debug, Error)]
pub enum ClientBuildError {
    #[error("failed to build the guarded HTTP client")]
    Build,
}

#[derive(Clone, Debug)]
pub struct GuardedClientConfig {
    pub wifi_ip: Ipv4Addr,
    pub rules: GuardRules,
    /// Allow loopback for local tests only. Production configs must keep this off.
    pub allow_loopback: bool,
    pub max_body_bytes: usize,
    pub connect_timeout: Duration,
    pub total_timeout: Duration,
}

impl GuardedClientConfig {
    pub fn new(wifi_ip: Ipv4Addr, rules: GuardRules) -> Self {
        Self {
            wifi_ip,
            rules,
            allow_loopback: false,
            max_body_bytes: 256 * 1024,
            connect_timeout: Duration::from_secs(4),
            total_timeout: Duration::from_secs(8),
        }
    }
}

pub struct GuardedHttpClient {
    client: reqwest::Client,
    rules: GuardRules,
    allow_loopback: bool,
    max_body_bytes: usize,
}

impl GuardedHttpClient {
    pub fn new(config: GuardedClientConfig) -> Result<Self, ClientBuildError> {
        let client = reqwest::Client::builder()
            .redirect(Policy::none())
            .no_proxy()
            .cookie_store(true)
            .local_address(IpAddr::V4(config.wifi_ip))
            .connect_timeout(config.connect_timeout)
            .timeout(config.total_timeout)
            .user_agent(format!("Konneva/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|_| ClientBuildError::Build)?;

        Ok(Self {
            client,
            rules: config.rules,
            allow_loopback: config.allow_loopback,
            max_body_bytes: config.max_body_bytes,
        })
    }

    pub fn rules(&self) -> &GuardRules {
        &self.rules
    }

    async fn request(
        &self,
        method: Method,
        url: Url,
        form: Option<SecretForm>,
    ) -> Result<HttpObservation, HttpError> {
        self.validate_url(&url, form.is_some())?;

        let started = Instant::now();
        let mut builder = self.client.request(method, url);

        if let Some(form) = form {
            let pairs: Vec<(&str, &str)> = form
                .iter()
                .map(|(name, value)| (name, value.expose_secret()))
                .collect();
            builder = builder.form(&pairs);
        }

        let mut response = builder.send().await.map_err(map_reqwest_error)?;
        let status = response.status().as_u16();

        if (300..400).contains(&status) {
            return Err(HttpError::Blocked(SafeMsg::new(
                "redirect refused by the credential guard",
            )));
        }

        let final_url = response.url().clone();
        let headers = response.headers().clone();
        let mut body = Vec::new();

        while let Some(chunk) = response.chunk().await.map_err(map_reqwest_error)? {
            if body.len().saturating_add(chunk.len()) > self.max_body_bytes {
                return Err(HttpError::TooLarge);
            }
            body.extend_from_slice(&chunk);
        }

        Ok(HttpObservation {
            final_url,
            status,
            headers,
            body,
            elapsed_ms: started.elapsed().as_millis() as u64,
        })
    }

    fn validate_url(&self, url: &Url, credential_bearing: bool) -> Result<(), HttpError> {
        if !url.username().is_empty() || url.password().is_some() {
            return Err(blocked("credentials in the URL are not allowed"));
        }

        if url.fragment().is_some() {
            return Err(blocked("URL fragments are not allowed"));
        }

        if credential_bearing && url.query().is_some() {
            return Err(blocked(
                "credential-bearing requests must not use a query string",
            ));
        }

        if !self
            .rules
            .allowed_schemes
            .iter()
            .any(|allowed| allowed.eq_ignore_ascii_case(url.scheme()))
        {
            return Err(blocked("scheme is not allowed"));
        }

        let host = url.host_str().ok_or_else(|| blocked("URL has no host"))?;
        if !self
            .rules
            .allowed_hosts
            .iter()
            .any(|allowed| allowed.eq_ignore_ascii_case(host))
        {
            return Err(blocked("host is not allowed"));
        }

        let port = url
            .port_or_known_default()
            .ok_or_else(|| blocked("URL has no port"))?;
        if !self.rules.allowed_ports.contains(&port) {
            return Err(blocked("port is not allowed"));
        }

        if !self
            .rules
            .allowed_path_prefixes
            .iter()
            .any(|prefix| path_matches(url.path(), prefix))
        {
            return Err(blocked("path is not allowed"));
        }

        if url.scheme().eq_ignore_ascii_case("http") {
            let Host::Ipv4(ip) = url.host().ok_or_else(|| blocked("URL has no host"))? else {
                return Err(blocked("HTTP portal host must be a literal IPv4 address"));
            };

            let allowed =
                ip.is_private() || ip.is_link_local() || (self.allow_loopback && ip.is_loopback());

            if !allowed {
                return Err(blocked("HTTP portal host must be a private IPv4 address"));
            }
        }

        Ok(())
    }
}

#[async_trait]
impl PortalHttp for GuardedHttpClient {
    async fn get(&self, url: Url) -> Result<HttpObservation, HttpError> {
        self.request(Method::GET, url, None).await
    }

    async fn post_form(&self, url: Url, form: SecretForm) -> Result<HttpObservation, HttpError> {
        self.request(Method::POST, url, Some(form)).await
    }
}

fn blocked(message: &str) -> HttpError {
    HttpError::Blocked(SafeMsg::new(message))
}

fn path_matches(path: &str, prefix: &str) -> bool {
    if prefix == "/" {
        return true;
    }

    let prefix = prefix.trim_end_matches('/');
    path == prefix || path.starts_with(&format!("{prefix}/"))
}

fn map_reqwest_error(error: reqwest::Error) -> HttpError {
    if error.is_timeout() {
        HttpError::Timeout
    } else if error.is_connect() {
        HttpError::Connect
    } else {
        HttpError::Other(SafeMsg::new("HTTP request failed"))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WifiMonitorEvent {
    Changed(WifiSnapshot),
    Disconnected,
    Unavailable(SafeMsg),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WifiNetwork {
    pub ssid: String,
    pub signal: Option<u8>,
    pub security: Option<String>,
    pub connected: bool,
}

#[derive(Debug, Error)]
pub enum NetError {
    #[error("NetworkManager/nmcli is unavailable")]
    Unavailable,
    #[error("network command failed: {0}")]
    Command(SafeMsg),
    #[error("could not parse NetworkManager output")]
    Parse,
    #[error("Wi-Fi monitoring is not supported on this platform")]
    PlatformUnsupported,
    #[error("source-address preflight failed: {0}")]
    Preflight(SafeMsg),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WifiReconnectResult {
    Activated,
    AlreadyConnected,
    NetworkNotInRange,
    OtherNetworkConnected,
    SavedProfileMissing,
}

#[async_trait]
pub trait WifiMonitor: Send + Sync {
    async fn start(
        &self,
        tx: tokio::sync::mpsc::UnboundedSender<WifiMonitorEvent>,
    ) -> Result<MonitorHandle, NetError>;

    async fn snapshot(&self) -> Result<Option<WifiSnapshot>, NetError>;
}

pub struct MonitorHandle {
    tasks: Vec<tokio::task::JoinHandle<()>>,
}

impl MonitorHandle {
    pub async fn stop(self) {
        for task in self.tasks {
            task.abort();
            let _ = task.await;
        }
    }
}

/// Initial Linux backend: `nmcli` event stream plus a 15-second poll fallback.
///
/// A direct NetworkManager D-Bus backend can replace this later without
/// changing the supervisor; the `WifiMonitor` trait is the boundary.
#[cfg(target_os = "linux")]
#[derive(Clone, Default)]
pub struct LinuxNmcliMonitor;

#[cfg(target_os = "linux")]
#[async_trait]
impl WifiMonitor for LinuxNmcliMonitor {
    async fn start(
        &self,
        tx: tokio::sync::mpsc::UnboundedSender<WifiMonitorEvent>,
    ) -> Result<MonitorHandle, NetError> {
        let last = Arc::new(Mutex::new(None::<Option<WifiSnapshot>>));

        match self.snapshot().await {
            Ok(snapshot) => emit_wifi(&tx, &last, snapshot),
            Err(error) => {
                let _ = tx.send(WifiMonitorEvent::Unavailable(SafeMsg::new(
                    error.to_string(),
                )));
            }
        }

        let mut tasks = Vec::new();

        let monitor = self.clone();
        let monitor_tx = tx.clone();
        let monitor_last = last.clone();
        tasks.push(tokio::spawn(async move {
            monitor.monitor_loop(monitor_tx, monitor_last).await;
        }));

        let poller = self.clone();
        let poll_last = last;
        tasks.push(tokio::spawn(async move {
            poller.poll_loop(tx, poll_last).await;
        }));

        Ok(MonitorHandle { tasks })
    }

    async fn snapshot(&self) -> Result<Option<WifiSnapshot>, NetError> {
        snapshot_nmcli().await
    }
}

#[cfg(target_os = "linux")]
impl LinuxNmcliMonitor {
    async fn monitor_loop(
        &self,
        tx: tokio::sync::mpsc::UnboundedSender<WifiMonitorEvent>,
        last: Arc<Mutex<Option<Option<WifiSnapshot>>>>,
    ) {
        let mut command = Command::new("nmcli");
        command
            .arg("monitor")
            .env("LC_ALL", "C")
            .env("LANG", "C")
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true);

        let Ok(mut child) = command.spawn() else {
            return;
        };

        let Some(stdout) = child.stdout.take() else {
            let _ = child.wait().await;
            return;
        };

        let mut lines = tokio::io::BufReader::new(stdout).lines();
        while let Ok(Some(_line)) = lines.next_line().await {
            if let Ok(snapshot) = self.snapshot().await {
                emit_wifi(&tx, &last, snapshot);
            }
        }

        let _ = child.wait().await;
    }

    async fn poll_loop(
        &self,
        tx: tokio::sync::mpsc::UnboundedSender<WifiMonitorEvent>,
        last: Arc<Mutex<Option<Option<WifiSnapshot>>>>,
    ) {
        let mut interval = tokio::time::interval(Duration::from_secs(15));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

        loop {
            interval.tick().await;
            match self.snapshot().await {
                Ok(snapshot) => emit_wifi(&tx, &last, snapshot),
                Err(error) => {
                    let _ = tx.send(WifiMonitorEvent::Unavailable(SafeMsg::new(
                        error.to_string(),
                    )));
                }
            }
        }
    }
}

#[cfg(not(target_os = "linux"))]
#[derive(Clone, Default)]
pub struct UnsupportedWifiMonitor;

#[cfg(not(target_os = "linux"))]
#[async_trait]
impl WifiMonitor for UnsupportedWifiMonitor {
    async fn start(
        &self,
        _tx: tokio::sync::mpsc::UnboundedSender<WifiMonitorEvent>,
    ) -> Result<MonitorHandle, NetError> {
        Err(NetError::PlatformUnsupported)
    }

    async fn snapshot(&self) -> Result<Option<WifiSnapshot>, NetError> {
        Err(NetError::PlatformUnsupported)
    }
}

/// Windows backend: query the WLAN adapter, connection profile and IPv4 route
/// through the built-in PowerShell networking cmdlets.
///
/// `netsh` output is localized, so the query uses `Get-NetAdapter`,
/// `Get-NetConnectionProfile`, `Get-NetIPConfiguration` and `Get-NetRoute`
/// instead. The script is fixed; no user input is interpolated.
#[cfg(target_os = "windows")]
#[derive(Clone, Default)]
pub struct WindowsWifiMonitor;

#[cfg(target_os = "windows")]
const WINDOWS_QUERY: &str = r#"$OutputEncoding = [Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)
$candidates = @(Get-NetAdapter -ErrorAction SilentlyContinue | Where-Object {
  $_.Status -eq 'Up' -and (
    $_.ifType -eq 71 -or
    $_.PhysicalMediaType -match '802\.11' -or
    $_.InterfaceDescription -match 'Wi-?Fi|Wireless|WLAN|802\.11'
  )
})
$wifi = $null
$netProfile = $null
foreach ($candidate in $candidates) {
  $candidateProfile = Get-NetConnectionProfile -InterfaceIndex $candidate.ifIndex -ErrorAction SilentlyContinue
  if ($null -ne $candidateProfile -and -not [string]::IsNullOrWhiteSpace($candidateProfile.Name)) {
    $wifi = $candidate
    $netProfile = $candidateProfile
    break
  }
}
if ($null -eq $wifi -and $candidates.Count -gt 0) { $wifi = $candidates[0] }
if ($null -eq $wifi) {
  [pscustomobject]@{ wifi = $false } | ConvertTo-Json -Compress
  exit 0
}
$ssid = $null
$ssidLine = (netsh wlan show interfaces | Select-String -Pattern '^\s*SSID\s*:' | Select-Object -First 1)
if ($null -ne $ssidLine) { $ssid = ($ssidLine.Line -split ':',2)[1].Trim() }
if ([string]::IsNullOrWhiteSpace($ssid) -and $null -ne $netProfile -and -not [string]::IsNullOrWhiteSpace($netProfile.Name)) { $ssid = $netProfile.Name }
$cfg = Get-NetIPConfiguration -InterfaceIndex $wifi.ifIndex -ErrorAction SilentlyContinue
$defaultRoute = @(Get-NetRoute -DestinationPrefix '0.0.0.0/0' -ErrorAction SilentlyContinue | Sort-Object -Property RouteMetric)[0]
$vpn = @(Get-NetAdapter -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Up' -and ($_.ifType -eq 131 -or $_.InterfaceDescription -match 'VPN|WireGuard|TAP|TUN|Wintun') })
$ipv4 = $null
if ($null -ne $cfg -and $null -ne $cfg.IPv4Address) { $ipv4 = @($cfg.IPv4Address)[0].IPAddress }
$gateway = $null
if ($null -ne $cfg -and $null -ne $cfg.IPv4DefaultGateway) { $gateway = @($cfg.IPv4DefaultGateway)[0].NextHop }
[pscustomobject]@{
  wifi = $true
  interface = $wifi.Name
  ssid = $ssid
  ipv4 = $ipv4
  gateway = $gateway
  defaultRoute = [bool]($null -ne $defaultRoute -and $defaultRoute.InterfaceIndex -eq $wifi.ifIndex)
  vpnActive = [bool]($vpn.Count -gt 0)
} | ConvertTo-Json -Compress
"#;

#[cfg(target_os = "windows")]
#[async_trait]
impl WifiMonitor for WindowsWifiMonitor {
    async fn start(
        &self,
        tx: tokio::sync::mpsc::UnboundedSender<WifiMonitorEvent>,
    ) -> Result<MonitorHandle, NetError> {
        let last = Arc::new(Mutex::new(None::<Option<WifiSnapshot>>));

        match self.snapshot().await {
            Ok(snapshot) => emit_wifi(&tx, &last, snapshot),
            Err(error) => {
                let _ = tx.send(WifiMonitorEvent::Unavailable(SafeMsg::new(
                    error.to_string(),
                )));
            }
        }

        let poller = self.clone();
        let mut tasks = Vec::new();
        tasks.push(tokio::spawn(async move {
            poller.poll_loop(tx, last).await;
        }));

        Ok(MonitorHandle { tasks })
    }

    async fn snapshot(&self) -> Result<Option<WifiSnapshot>, NetError> {
        snapshot_windows().await
    }
}

#[cfg(target_os = "windows")]
impl WindowsWifiMonitor {
    async fn poll_loop(
        &self,
        tx: tokio::sync::mpsc::UnboundedSender<WifiMonitorEvent>,
        last: Arc<Mutex<Option<Option<WifiSnapshot>>>>,
    ) {
        let mut interval = tokio::time::interval(Duration::from_secs(15));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

        loop {
            interval.tick().await;
            match self.snapshot().await {
                Ok(snapshot) => emit_wifi(&tx, &last, snapshot),
                Err(error) => {
                    let _ = tx.send(WifiMonitorEvent::Unavailable(SafeMsg::new(
                        error.to_string(),
                    )));
                }
            }
        }
    }
}

#[cfg(target_os = "windows")]
async fn snapshot_windows() -> Result<Option<WifiSnapshot>, NetError> {
    let mut command = Command::new("powershell.exe");
    command
        .args(["-NoProfile", "-NonInteractive", "-Command", WINDOWS_QUERY])
        .stdin(Stdio::null());
    // Do not flash a console window from the GUI app.
    command.creation_flags(0x0800_0000);

    let output = command.output().await.map_err(|error| {
        tracing::warn!(target: "konneva", "could not start the Windows network query: {error}");
        NetError::Command(SafeMsg::new("could not start the Windows network query"))
    })?;
    if !output.status.success() {
        let stderr = decode_windows_output(&output.stderr);
        tracing::warn!(
            target: "konneva",
            "Windows network query failed: {}",
            stderr.trim()
        );
        return Err(NetError::Command(SafeMsg::new(
            "Windows network query failed",
        )));
    }

    let stdout = decode_windows_output(&output.stdout);
    let parsed = parse_windows_snapshot(&stdout).inspect_err(|_| {
        tracing::warn!(
            target: "konneva",
            "Windows network query returned unparseable output ({} bytes)",
            output.stdout.len()
        );
    })?;

    if let Some(mut snapshot) = parsed {
        if snapshot.ssid.is_none() {
            // Get-NetConnectionProfile occasionally has no profile for a
            // connected Wi-Fi adapter. netsh still reports the SSID.
            snapshot.ssid = windows_connected_ssid().await;
        }
        Ok(Some(snapshot))
    } else {
        Ok(None)
    }
}

#[cfg(target_os = "windows")]
async fn windows_connected_ssid() -> Option<String> {
    let mut command = Command::new("netsh.exe");
    command
        .args(["wlan", "show", "interfaces"])
        .stdin(Stdio::null())
        .stderr(Stdio::null());
    command.creation_flags(0x0800_0000);

    let output = tokio::time::timeout(Duration::from_secs(10), command.output())
        .await
        .ok()?
        .ok()?;
    if !output.status.success() {
        return None;
    }
    parse_netsh_ssid(&decode_windows_output(&output.stdout))
}

#[cfg_attr(not(any(target_os = "windows", test)), allow(dead_code))]
fn parse_netsh_ssid(raw: &str) -> Option<String> {
    raw.lines().find_map(|line| {
        let trimmed = line.trim();
        if !trimmed.starts_with("SSID") || trimmed.starts_with("BSSID") {
            return None;
        }
        let (_, value) = trimmed.split_once(':')?;
        let ssid = value.trim();
        if ssid.is_empty() {
            None
        } else {
            Some(ssid.to_string())
        }
    })
}

#[cfg_attr(not(any(target_os = "windows", test)), allow(dead_code))]
fn decode_windows_output(bytes: &[u8]) -> String {
    let (bytes, utf16) = if bytes.starts_with(&[0xFF, 0xFE]) {
        (&bytes[2..], true)
    } else if bytes.len() >= 4 && bytes[1] == 0 && bytes[3] == 0 {
        (bytes, true)
    } else {
        (bytes, false)
    };

    if utf16 {
        let units: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
            .collect();
        String::from_utf16_lossy(&units)
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

#[cfg_attr(not(any(target_os = "windows", test)), allow(dead_code))]
fn parse_windows_snapshot(raw: &str) -> Result<Option<WifiSnapshot>, NetError> {
    let text = raw.trim_start_matches('\u{feff}').trim();
    let value: serde_json::Value = serde_json::from_str(text).map_err(|_| NetError::Parse)?;

    if !value
        .get("wifi")
        .and_then(|field| field.as_bool())
        .unwrap_or(false)
    {
        return Ok(None);
    }

    let text_field = |name: &str| {
        value
            .get(name)
            .and_then(|field| field.as_str())
            .map(str::to_string)
    };
    let ip_field = |name: &str| text_field(name).and_then(|field| field.parse::<Ipv4Addr>().ok());

    Ok(Some(WifiSnapshot {
        ssid: text_field("ssid").filter(|field| !field.is_empty()),
        ipv4: ip_field("ipv4"),
        gateway: ip_field("gateway"),
        interface: text_field("interface")
            .filter(|field| !field.is_empty())
            .unwrap_or_else(|| "Wi-Fi".to_string()),
        is_default_route: value
            .get("defaultRoute")
            .and_then(|field| field.as_bool())
            .unwrap_or(false),
        vpn_active: value
            .get("vpnActive")
            .and_then(|field| field.as_bool())
            .unwrap_or(false),
    }))
}

/// Read a fresh current Wi-Fi snapshot, bypassing the supervisor's cached status.
pub async fn current_wifi() -> Result<Option<WifiSnapshot>, NetError> {
    #[cfg(target_os = "linux")]
    {
        snapshot_nmcli().await
    }
    #[cfg(target_os = "windows")]
    {
        snapshot_windows().await
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        Err(NetError::PlatformUnsupported)
    }
}

/// List nearby Wi-Fi networks for setup and explicit scans.
///
/// Scanning is read-only and never changes the active connection.
pub async fn scan_networks() -> Result<Vec<WifiNetwork>, NetError> {
    #[cfg(target_os = "linux")]
    {
        scan_networks_linux().await
    }
    #[cfg(target_os = "windows")]
    {
        scan_networks_windows().await
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        Err(NetError::PlatformUnsupported)
    }
}

#[cfg(target_os = "linux")]
async fn scan_networks_linux() -> Result<Vec<WifiNetwork>, NetError> {
    let output = tokio::time::timeout(
        Duration::from_secs(15),
        run_command(
            "nmcli",
            &[
                "-t",
                "-f",
                "IN-USE,SSID,SIGNAL,SECURITY",
                "device",
                "wifi",
                "list",
                "--rescan",
                "yes",
            ],
        ),
    )
    .await
    .map_err(|_| NetError::Command(SafeMsg::new("Wi-Fi scan timed out")))??;

    Ok(parse_nmcli_networks(&output))
}

#[cfg(target_os = "linux")]
fn parse_nmcli_networks(output: &str) -> Vec<WifiNetwork> {
    let mut networks: BTreeMap<String, WifiNetwork> = BTreeMap::new();

    for line in output.lines() {
        let fields = split_terse(line);
        if fields.len() < 4 {
            continue;
        }
        let ssid = fields[1].trim().to_string();
        if ssid.is_empty() || ssid == "--" {
            continue;
        }
        let signal = fields[2].trim().parse::<u8>().ok();
        let security = match fields[3].trim() {
            "" | "--" => None,
            value => Some(value.to_string()),
        };
        let connected = fields[0].trim() == "*";

        networks
            .entry(ssid.clone())
            .and_modify(|network| {
                network.connected |= connected;
                network.signal = strongest(network.signal, signal);
                if network.security.is_none() {
                    network.security = security.clone();
                }
            })
            .or_insert(WifiNetwork {
                ssid,
                signal,
                security,
                connected,
            });
    }

    sort_networks(networks)
}

#[cfg(target_os = "windows")]
async fn scan_networks_windows() -> Result<Vec<WifiNetwork>, NetError> {
    // Prefer the profile lookup, but netsh is a useful fallback when Windows
    // does not expose a connection profile (or PowerShell output changes).
    let connected_ssid = match snapshot_windows().await {
        Ok(Some(snapshot)) if snapshot.ssid.is_some() => snapshot.ssid,
        _ => windows_connected_ssid().await,
    };

    let mut command = Command::new("netsh.exe");
    command
        .args(["wlan", "show", "networks", "mode=bssid"])
        .stdin(Stdio::null())
        .stderr(Stdio::null());
    command.creation_flags(0x0800_0000);

    let output = tokio::time::timeout(Duration::from_secs(15), command.output())
        .await
        .map_err(|_| NetError::Command(SafeMsg::new("Wi-Fi scan timed out")))?
        .map_err(|_| NetError::Command(SafeMsg::new("could not start the Windows Wi-Fi scan")))?;
    if !output.status.success() {
        return Err(NetError::Command(SafeMsg::new("Windows Wi-Fi scan failed")));
    }

    Ok(parse_netsh_networks(
        &decode_windows_output(&output.stdout),
        connected_ssid.as_deref(),
    ))
}

#[cfg_attr(not(any(target_os = "windows", test)), allow(dead_code))]
fn parse_netsh_networks(raw: &str, connected_ssid: Option<&str>) -> Vec<WifiNetwork> {
    let mut networks: Vec<WifiNetwork> = Vec::new();
    let mut current: Option<usize> = None;

    for line in raw.lines() {
        let trimmed = line.trim();

        if let Some(rest) = trimmed.strip_prefix("SSID ") {
            let Some((_, value)) = rest.split_once(':') else {
                current = None;
                continue;
            };
            let ssid = value.trim();
            if ssid.is_empty() {
                current = None;
                continue;
            }
            networks.push(WifiNetwork {
                ssid: ssid.to_string(),
                signal: None,
                security: None,
                connected: connected_ssid == Some(ssid),
            });
            current = Some(networks.len() - 1);
        } else if let Some(rest) = trimmed.strip_prefix("Authentication") {
            if let (Some(index), Some((_, value))) = (current, rest.split_once(':')) {
                let security = value.trim();
                if !security.is_empty() {
                    networks[index].security = Some(security.to_string());
                }
            }
        } else if let Some(rest) = trimmed.strip_prefix("Signal")
            && let (Some(index), Some((_, value))) = (current, rest.split_once(':'))
            && let Ok(signal) = value.trim().trim_end_matches('%').parse::<u8>()
        {
            networks[index].signal = strongest(networks[index].signal, Some(signal));
        }
    }

    let mut merged: BTreeMap<String, WifiNetwork> = BTreeMap::new();
    for network in networks {
        merged
            .entry(network.ssid.clone())
            .and_modify(|existing| {
                existing.connected |= network.connected;
                existing.signal = strongest(existing.signal, network.signal);
                if existing.security.is_none() {
                    existing.security = network.security.clone();
                }
            })
            .or_insert(network);
    }

    sort_networks(merged)
}

/// Reconnect only to an exact SSID that already has an OS-saved profile.
///
/// Check the live snapshot before scanning, after scanning, and immediately
/// before activation. A connected Wi-Fi network cancels the attempt even if its
/// SSID is unreadable.
pub async fn reconnect_saved_network(
    ssid: &str,
    interface: &str,
) -> Result<WifiReconnectResult, NetError> {
    if ssid.trim().is_empty() || interface.trim().is_empty() {
        return Err(NetError::Parse);
    }

    if let Some(result) = check_reconnect_guard(ssid).await? {
        return Ok(result);
    }

    let networks = scan_networks().await?;
    if !networks.iter().any(|network| network.ssid == ssid) {
        return Ok(WifiReconnectResult::NetworkNotInRange);
    }

    // Scanning can take several seconds; a fresh check closes most of the race
    // where the user joins another network while the scan is running.
    if let Some(result) = check_reconnect_guard(ssid).await? {
        return Ok(result);
    }

    #[cfg(target_os = "linux")]
    {
        activate_saved_linux(ssid, interface).await
    }
    #[cfg(target_os = "windows")]
    {
        activate_saved_windows(ssid, interface).await
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        let _ = (ssid, interface);
        Err(NetError::PlatformUnsupported)
    }
}

async fn check_reconnect_guard(ssid: &str) -> Result<Option<WifiReconnectResult>, NetError> {
    let current = current_wifi().await?;
    Ok(reconnect_current_guard(current.as_ref(), ssid))
}

fn reconnect_current_guard(
    current: Option<&WifiSnapshot>,
    target_ssid: &str,
) -> Option<WifiReconnectResult> {
    match current {
        Some(snapshot) if snapshot.ssid.as_deref() == Some(target_ssid) => {
            Some(WifiReconnectResult::AlreadyConnected)
        }
        Some(_) => Some(WifiReconnectResult::OtherNetworkConnected),
        None => None,
    }
}

#[cfg(target_os = "linux")]
async fn run_command_timeout(
    program: &str,
    args: &[&str],
    timeout: Duration,
) -> Result<String, NetError> {
    tokio::time::timeout(timeout, run_command(program, args))
        .await
        .map_err(|_| NetError::Command(SafeMsg::new(format!("{program} timed out"))))?
}

/// Activate an existing NetworkManager Wi-Fi profile by UUID.
///
/// This never creates a profile and never passes a Wi-Fi password or reads
/// secrets; the OS must already own a saved connection for this exact SSID.
#[cfg(target_os = "linux")]
async fn activate_saved_linux(
    ssid: &str,
    interface: &str,
) -> Result<WifiReconnectResult, NetError> {
    let profiles = run_command_timeout(
        "nmcli",
        &["-t", "-f", "UUID,TYPE", "connection", "show"],
        Duration::from_secs(15),
    )
    .await?;

    for line in profiles.lines() {
        let fields = split_terse(line);
        if fields.len() < 2 || fields[1].trim() != "802-11-wireless" {
            continue;
        }
        let uuid = fields[0].trim();
        if uuid.is_empty() {
            continue;
        }
        let details = run_command_timeout(
            "nmcli",
            &[
                "-t",
                "-f",
                "802-11-wireless.ssid",
                "connection",
                "show",
                "uuid",
                uuid,
            ],
            Duration::from_secs(10),
        )
        .await?;
        let profile_ssid = details.lines().find_map(|line| {
            let fields = split_terse(line);
            (fields.len() >= 2).then(|| fields[1].clone())
        });
        if profile_ssid.as_deref() != Some(ssid) {
            continue;
        }

        // The user may have connected during the saved-profile lookup.
        if let Some(result) = check_reconnect_guard(ssid).await? {
            return Ok(result);
        }

        run_command_timeout(
            "nmcli",
            &[
                "-w",
                "20",
                "connection",
                "up",
                "uuid",
                uuid,
                "ifname",
                interface,
            ],
            Duration::from_secs(25),
        )
        .await?;
        return Ok(WifiReconnectResult::Activated);
    }

    Ok(WifiReconnectResult::SavedProfileMissing)
}

#[cfg(target_os = "windows")]
async fn run_netsh(args: &[&str], timeout: Duration) -> Result<String, NetError> {
    let mut command = Command::new("netsh.exe");
    command
        .arg("wlan")
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    command.creation_flags(0x0800_0000);

    let output = tokio::time::timeout(timeout, command.output())
        .await
        .map_err(|_| NetError::Command(SafeMsg::new("Wi-Fi reconnect command timed out")))?
        .map_err(|_| {
            NetError::Command(SafeMsg::new("could not start the Wi-Fi reconnect command"))
        })?;
    if !output.status.success() {
        return Err(NetError::Command(SafeMsg::new(
            "Windows Wi-Fi reconnect command failed",
        )));
    }
    Ok(decode_windows_output(&output.stdout))
}

#[cfg(target_os = "windows")]
async fn activate_saved_windows(
    ssid: &str,
    interface: &str,
) -> Result<WifiReconnectResult, NetError> {
    let raw_profiles = run_netsh(&["show", "profiles"], Duration::from_secs(15)).await?;
    for profile in parse_netsh_profile_names(&raw_profiles) {
        let profile_arg = format!("name={profile}");
        let raw_profile =
            run_netsh(&["show", "profile", &profile_arg], Duration::from_secs(10)).await?;
        if !parse_netsh_profile_ssids(&raw_profile)
            .iter()
            .any(|profile_ssid| profile_ssid == ssid)
        {
            continue;
        }

        let name_arg = format!("name={profile}");
        let ssid_arg = format!("ssid={ssid}");
        let interface_arg = format!("interface={interface}");
        if let Some(result) = check_reconnect_guard(ssid).await? {
            return Ok(result);
        }
        run_netsh(
            &["connect", &name_arg, &ssid_arg, &interface_arg],
            Duration::from_secs(25),
        )
        .await?;
        return Ok(WifiReconnectResult::Activated);
    }
    Ok(WifiReconnectResult::SavedProfileMissing)
}

#[cfg_attr(not(any(target_os = "windows", test)), allow(dead_code))]
fn parse_netsh_profile_names(raw: &str) -> Vec<String> {
    raw.lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if !trimmed.starts_with("All User Profile")
                && !trimmed.starts_with("Current User Profile")
            {
                return None;
            }
            let (_, value) = trimmed.split_once(':')?;
            let name = value.trim();
            (!name.is_empty()).then(|| name.to_string())
        })
        .collect()
}

#[cfg_attr(not(any(target_os = "windows", test)), allow(dead_code))]
fn parse_netsh_profile_ssids(raw: &str) -> Vec<String> {
    raw.lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if !trimmed.starts_with("SSID name") {
                return None;
            }
            let (_, value) = trimmed.split_once(':')?;
            let ssid = value.trim().trim_matches('"');
            (!ssid.is_empty()).then(|| ssid.to_string())
        })
        .collect()
}

fn strongest(current: Option<u8>, candidate: Option<u8>) -> Option<u8> {
    match (current, candidate) {
        (Some(left), Some(right)) => Some(left.max(right)),
        (Some(value), None) | (None, Some(value)) => Some(value),
        (None, None) => None,
    }
}

fn sort_networks(networks: BTreeMap<String, WifiNetwork>) -> Vec<WifiNetwork> {
    let mut networks: Vec<WifiNetwork> = networks.into_values().collect();
    networks.sort_by(|left, right| {
        right
            .signal
            .unwrap_or(0)
            .cmp(&left.signal.unwrap_or(0))
            .then_with(|| left.ssid.cmp(&right.ssid))
    });
    networks
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateInfo {
    pub version: String,
    pub url: String,
}

const UPDATE_MANIFEST_URL: &str =
    "https://raw.githubusercontent.com/TalibMushtaq/Konneva/main/update.json";

/// Notify-only update check. It reads a small static manifest and returns a
/// trusted GitHub release URL; it never downloads or installs anything.
///
/// Failures are intentionally silent: an update check must not interrupt
/// portal login or show an error when the user is offline.
pub async fn check_for_update() -> Option<UpdateInfo> {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(4))
        .timeout(Duration::from_secs(8))
        .user_agent(format!("Konneva/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .ok()?;

    let response = client.get(UPDATE_MANIFEST_URL).send().await.ok()?;
    if !response.status().is_success() {
        return None;
    }
    let body = response.text().await.ok()?;
    update_from_manifest(env!("CARGO_PKG_VERSION"), &body)
}

fn update_from_manifest(current: &str, body: &str) -> Option<UpdateInfo> {
    let manifest: serde_json::Value = serde_json::from_str(body).ok()?;
    let latest = semver::Version::parse(manifest.get("version")?.as_str()?).ok()?;
    let current = semver::Version::parse(current).ok()?;
    if latest <= current {
        return None;
    }

    Some(UpdateInfo {
        version: latest.to_string(),
        url: format!("https://github.com/TalibMushtaq/Konneva/releases/tag/v{latest}"),
    })
}

/// Prove the portal is reachable from the Wi-Fi source address before sending
/// credentials. This is not a substitute for the HTTP guard; it is a path check.
pub async fn preflight_tcp_from(
    wifi_ip: Ipv4Addr,
    host: Ipv4Addr,
    port: u16,
    timeout: Duration,
) -> Result<(), NetError> {
    let socket = TcpSocket::new_v4()
        .map_err(|_| NetError::Preflight(SafeMsg::new("could not create TCP socket")))?;
    socket
        .bind(SocketAddr::new(IpAddr::V4(wifi_ip), 0))
        .map_err(|_| {
            NetError::Preflight(SafeMsg::new(
                "could not bind TCP socket to the Wi-Fi source address",
            ))
        })?;

    match tokio::time::timeout(
        timeout,
        socket.connect(SocketAddr::new(IpAddr::V4(host), port)),
    )
    .await
    {
        Ok(Ok(stream)) => {
            drop(stream);
            Ok(())
        }
        Ok(Err(_)) => Err(NetError::Preflight(SafeMsg::new(
            "TCP connect to the portal failed",
        ))),
        Err(_) => Err(NetError::Preflight(SafeMsg::new(
            "TCP connect to the portal timed out",
        ))),
    }
}

#[cfg(target_os = "linux")]
async fn snapshot_nmcli() -> Result<Option<WifiSnapshot>, NetError> {
    let devices = run_command(
        "nmcli",
        &[
            "-t",
            "-f",
            "DEVICE,TYPE,STATE,CONNECTION",
            "device",
            "status",
        ],
    )
    .await?;
    let Some(interface) = parse_wifi_interface(&devices) else {
        return Ok(None);
    };

    let wifi = run_command("nmcli", &["-t", "-f", "ACTIVE,SSID", "dev", "wifi"]).await?;
    let ssid = parse_active_ssid(&wifi).filter(|ssid| !ssid.is_empty() && ssid != "--");

    let ip4 = run_command(
        "nmcli",
        &[
            "-t",
            "-f",
            "IP4.ADDRESS,IP4.GATEWAY",
            "device",
            "show",
            interface.as_str(),
        ],
    )
    .await?;
    let (ipv4, gateway) = parse_ip4(&ip4);

    let routes = run_command("ip", &["route", "show", "default"])
        .await
        .unwrap_or_default();
    let is_default_route = is_default_route(&routes, &interface);
    let vpn = run_command(
        "nmcli",
        &[
            "-t",
            "-f",
            "TYPE,NAME,DEVICE",
            "connection",
            "show",
            "--active",
        ],
    )
    .await
    .unwrap_or_default();

    Ok(Some(WifiSnapshot {
        ssid,
        ipv4,
        gateway,
        interface,
        is_default_route,
        vpn_active: vpn_active(&vpn),
    }))
}

#[cfg(target_os = "linux")]
async fn run_command(program: &str, args: &[&str]) -> Result<String, NetError> {
    let output = Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .env("LANG", "C")
        .kill_on_drop(true)
        .output()
        .await
        .map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                NetError::Unavailable
            } else {
                NetError::Command(SafeMsg::new(format!("could not run {program}")))
            }
        })?;

    if !output.status.success() {
        return Err(NetError::Command(SafeMsg::new(format!(
            "{program} exited unsuccessfully"
        ))));
    }

    String::from_utf8(output.stdout).map_err(|_| NetError::Parse)
}

fn emit_wifi(
    tx: &tokio::sync::mpsc::UnboundedSender<WifiMonitorEvent>,
    last: &Arc<Mutex<Option<Option<WifiSnapshot>>>>,
    snapshot: Option<WifiSnapshot>,
) {
    let Ok(mut guard) = last.lock() else {
        return;
    };

    if guard.as_ref() == Some(&snapshot) {
        return;
    }
    *guard = Some(snapshot.clone());

    let event = match snapshot {
        Some(snapshot) => WifiMonitorEvent::Changed(snapshot),
        None => WifiMonitorEvent::Disconnected,
    };
    let _ = tx.send(event);
}

fn split_terse(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut chars = line.chars();

    while let Some(character) = chars.next() {
        match character {
            '\\' => {
                if let Some(next) = chars.next() {
                    current.push(next);
                }
            }
            ':' => {
                fields.push(std::mem::take(&mut current));
            }
            _ => current.push(character),
        }
    }

    fields.push(current);
    fields
}

fn parse_wifi_interface(output: &str) -> Option<String> {
    output.lines().find_map(|line| {
        let fields = split_terse(line);
        if fields.len() >= 3 && fields[1] == "wifi" && fields[2].starts_with("connected") {
            Some(fields[0].clone())
        } else {
            None
        }
    })
}

fn parse_active_ssid(output: &str) -> Option<String> {
    output.lines().find_map(|line| {
        let fields = split_terse(line);
        if fields.len() >= 2 && fields[0] == "yes" {
            Some(fields[1].clone())
        } else {
            None
        }
    })
}

fn parse_ip4(output: &str) -> (Option<Ipv4Addr>, Option<Ipv4Addr>) {
    let mut ipv4 = None;
    let mut gateway = None;

    for line in output.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let key = key.split('[').next().unwrap_or(key);

        if key == "IP4.ADDRESS" {
            let address = value.split('/').next().unwrap_or(value);
            ipv4 = address.parse().ok();
        } else if key == "IP4.GATEWAY" {
            gateway = value.trim().parse().ok();
        }
    }

    (ipv4, gateway)
}

fn is_default_route(output: &str, interface: &str) -> bool {
    output.lines().any(|line| {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        tokens
            .windows(2)
            .any(|pair| pair[0] == "dev" && pair[1] == interface)
    })
}

fn vpn_active(output: &str) -> bool {
    output.lines().any(|line| {
        let connection_type = line.split(':').next().unwrap_or_default();
        matches!(connection_type, "vpn" | "wireguard")
    })
}

#[cfg(test)]
mod monitor_tests {
    use super::*;

    #[test]
    fn parses_terse_escaping() {
        assert_eq!(
            split_terse(r"yes:Campus\:WiFi\\2"),
            vec!["yes", "Campus:WiFi\\2"]
        );
    }

    #[test]
    fn parses_wifi_interface() {
        let output = "wlan0:wifi:connected:Campus\nenp46s0:ethernet:unavailable:\n";
        assert_eq!(parse_wifi_interface(output).as_deref(), Some("wlan0"));
    }

    #[test]
    fn parses_active_ssid() {
        let output = "no:Other\nyes:Campus WiFi\n";
        assert_eq!(parse_active_ssid(output).as_deref(), Some("Campus WiFi"));
    }

    #[test]
    fn parses_ip_and_gateway() {
        let output = "IP4.ADDRESS[1]:192.168.141.119/19\nIP4.GATEWAY:192.168.150.1\n";
        let (ip, gateway) = parse_ip4(output);
        assert_eq!(ip, Some("192.168.141.119".parse().expect("IP")));
        assert_eq!(gateway, Some("192.168.150.1".parse().expect("gateway")));
    }

    #[test]
    fn detects_default_route() {
        let output = "default via 192.168.150.1 dev wlan0 proto dhcp metric 600\n";
        assert!(is_default_route(output, "wlan0"));
        assert!(!is_default_route(output, "eth0"));
    }

    #[test]
    fn detects_active_vpn_connections() {
        assert!(vpn_active("vpn:Work:--\n802-11-wireless:Campus:wlan0\n"));
        assert!(vpn_active("wireguard:Office:tun0\n"));
        assert!(!vpn_active("802-11-wireless:Campus:wlan0\n"));
        assert!(!vpn_active(""));
    }

    #[tokio::test]
    async fn preflight_connects_to_a_local_listener() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let port = listener.local_addr().expect("local addr").port();
        let accept = tokio::spawn(async move {
            let _ = listener.accept().await;
        });

        preflight_tcp_from(
            "127.0.0.1".parse().expect("source"),
            "127.0.0.1".parse().expect("host"),
            port,
            Duration::from_secs(2),
        )
        .await
        .expect("preflight should connect");

        accept.await.expect("accept task");
    }

    #[tokio::test]
    #[ignore = "requires NetworkManager/nmcli and an active Wi-Fi connection"]
    async fn live_nmcli_snapshot() {
        let monitor = LinuxNmcliMonitor;
        let snapshot = monitor
            .snapshot()
            .await
            .expect("snapshot")
            .expect("active Wi-Fi");
        println!(
            "interface={} ssid_present={} ip_present={} gateway_present={} default_route={}",
            snapshot.interface,
            snapshot.ssid.is_some(),
            snapshot.ipv4.is_some(),
            snapshot.gateway.is_some(),
            snapshot.is_default_route
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use konneva_types::SecretString;
    use wiremock::matchers::{body_string_contains, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn server_url(server: &MockServer, path: &str) -> Url {
        Url::parse(&format!("{}{}", server.uri(), path)).expect("valid mock URL")
    }

    fn config(server: &MockServer, path_prefix: &str) -> GuardedClientConfig {
        let uri = Url::parse(&server.uri()).expect("valid mock URI");
        let port = uri.port().expect("mock server port");
        let mut config = GuardedClientConfig::new(
            "127.0.0.1".parse().expect("valid IPv4"),
            GuardRules::http("127.0.0.1", port, path_prefix),
        );
        config.allow_loopback = true;
        config.max_body_bytes = 1024;
        config.connect_timeout = Duration::from_secs(1);
        config.total_timeout = Duration::from_secs(2);
        config
    }

    #[tokio::test]
    async fn allows_allowlisted_get() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/login"))
            .respond_with(ResponseTemplate::new(200).set_body_string("ok"))
            .mount(&server)
            .await;

        let client = GuardedHttpClient::new(config(&server, "/login")).expect("client");
        let observation = client
            .get(server_url(&server, "/login"))
            .await
            .expect("request should pass");

        assert_eq!(observation.status, 200);
        assert_eq!(observation.body_text(), "ok");
    }

    #[tokio::test]
    async fn posts_a_form_with_one_credential_body() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/login.xml"))
            .and(body_string_contains("password=hunter2"))
            .respond_with(ResponseTemplate::new(200).set_body_string("ok"))
            .mount(&server)
            .await;

        let client = GuardedHttpClient::new(config(&server, "/login.xml")).expect("client");
        let mut form = SecretForm::new();
        form.push_public("mode", "191");
        form.push_public("username", "student");
        form.push_secret("password", SecretString::from("hunter2"));

        let observation = client
            .post_form(server_url(&server, "/login.xml"), form)
            .await
            .expect("request should pass");

        assert_eq!(observation.status, 200);
    }

    #[tokio::test]
    async fn refuses_redirects() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/redirect"))
            .respond_with(
                ResponseTemplate::new(302).insert_header("Location", "http://198.51.100.7/login"),
            )
            .mount(&server)
            .await;

        let client = GuardedHttpClient::new(config(&server, "/")).expect("client");
        let error = client
            .get(server_url(&server, "/redirect"))
            .await
            .expect_err("redirect must be refused");

        assert!(matches!(error, HttpError::Blocked(_)));
    }

    #[tokio::test]
    async fn refuses_public_http_hosts() {
        let rules = GuardRules::http("198.51.100.7", 8090, "/login.xml");
        let config = GuardedClientConfig::new("127.0.0.1".parse().expect("IPv4"), rules);
        let client = GuardedHttpClient::new(config).expect("client");
        let url = Url::parse("http://198.51.100.7:8090/login.xml").expect("URL");

        let error = client
            .get(url)
            .await
            .expect_err("public HTTP host must fail");
        assert!(matches!(error, HttpError::Blocked(_)));
    }

    #[tokio::test]
    async fn refuses_wrong_port_host_and_path() {
        let server = MockServer::start().await;
        let uri = Url::parse(&server.uri()).expect("URI");
        let port = uri.port().expect("port");

        let wrong_port_rules = GuardRules::http("127.0.0.1", port + 1, "/login");
        let mut wrong_port_config =
            GuardedClientConfig::new("127.0.0.1".parse().expect("IPv4"), wrong_port_rules);
        wrong_port_config.allow_loopback = true;
        let client = GuardedHttpClient::new(wrong_port_config).expect("client");
        let error = client
            .get(server_url(&server, "/login"))
            .await
            .expect_err("wrong port must fail");
        assert!(matches!(error, HttpError::Blocked(_)));

        let wrong_host_rules = GuardRules::http("example.com", port, "/login");
        let mut wrong_host_config =
            GuardedClientConfig::new("127.0.0.1".parse().expect("IPv4"), wrong_host_rules);
        wrong_host_config.allow_loopback = true;
        let client = GuardedHttpClient::new(wrong_host_config).expect("client");
        let error = client
            .get(server_url(&server, "/login"))
            .await
            .expect_err("wrong host must fail");
        assert!(matches!(error, HttpError::Blocked(_)));

        let client = GuardedHttpClient::new(config(&server, "/other")).expect("client");
        let error = client
            .get(server_url(&server, "/login"))
            .await
            .expect_err("wrong path must fail");
        assert!(matches!(error, HttpError::Blocked(_)));
    }

    #[tokio::test]
    async fn refuses_query_strings_for_credential_requests() {
        let server = MockServer::start().await;
        let client = GuardedHttpClient::new(config(&server, "/login.xml")).expect("client");
        let url = server_url(&server, "/login.xml?token=abc");
        let form = SecretForm::new();

        let error = client
            .post_form(url, form)
            .await
            .expect_err("query must fail");
        assert!(matches!(error, HttpError::Blocked(_)));
    }

    #[tokio::test]
    async fn refuses_url_userinfo() {
        let server = MockServer::start().await;
        let client = GuardedHttpClient::new(config(&server, "/login")).expect("client");
        let url = Url::parse(&format!(
            "http://user:pass@127.0.0.1:{}/login",
            Url::parse(&server.uri())
                .expect("URI")
                .port()
                .expect("port")
        ))
        .expect("URL");

        let error = client.get(url).await.expect_err("userinfo must fail");
        assert!(matches!(error, HttpError::Blocked(_)));
    }

    #[tokio::test]
    async fn times_out_slow_responses() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/slow"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_delay(Duration::from_millis(500))
                    .set_body_string("late"),
            )
            .mount(&server)
            .await;

        let mut config = config(&server, "/slow");
        config.total_timeout = Duration::from_millis(50);
        let client = GuardedHttpClient::new(config).expect("client");

        let error = client
            .get(server_url(&server, "/slow"))
            .await
            .expect_err("slow response must time out");
        assert!(matches!(error, HttpError::Timeout));
    }

    #[tokio::test]
    async fn caps_response_body() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/large"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(vec![b'x'; 64]))
            .mount(&server)
            .await;

        let mut config = config(&server, "/large");
        config.max_body_bytes = 8;
        let client = GuardedHttpClient::new(config).expect("client");

        let error = client
            .get(server_url(&server, "/large"))
            .await
            .expect_err("oversized body must fail");
        assert!(matches!(error, HttpError::TooLarge));
    }

    #[test]
    fn parses_a_windows_wifi_snapshot() {
        let json = "\u{feff}{\"wifi\":true,\"interface\":\"Wi-Fi\",\"ssid\":\"Campus\",\"ipv4\":\"192.168.1.20\",\"gateway\":\"192.168.1.1\",\"defaultRoute\":true,\"vpnActive\":false}";
        let snapshot = parse_windows_snapshot(json)
            .expect("valid payload")
            .expect("Wi-Fi is up");

        assert_eq!(snapshot.ssid.as_deref(), Some("Campus"));
        assert_eq!(snapshot.ipv4, Some(Ipv4Addr::new(192, 168, 1, 20)));
        assert_eq!(snapshot.gateway, Some(Ipv4Addr::new(192, 168, 1, 1)));
        assert_eq!(snapshot.interface, "Wi-Fi");
        assert!(snapshot.is_default_route);
        assert!(!snapshot.vpn_active);
    }

    #[test]
    fn treats_a_missing_windows_wifi_adapter_as_disconnected() {
        assert!(
            parse_windows_snapshot(r#"{"wifi":false}"#)
                .expect("valid payload")
                .is_none()
        );
    }

    #[test]
    fn keeps_windows_vpn_state_and_tolerates_missing_addresses() {
        let json = r#"{"wifi":true,"interface":"Wi-Fi","ssid":null,"ipv4":null,"gateway":null,"defaultRoute":false,"vpnActive":true}"#;
        let snapshot = parse_windows_snapshot(json)
            .expect("valid payload")
            .expect("Wi-Fi is up");

        assert!(snapshot.ssid.is_none());
        assert!(snapshot.ipv4.is_none());
        assert!(snapshot.gateway.is_none());
        assert!(snapshot.vpn_active);
    }

    #[test]
    fn rejects_malformed_windows_network_output() {
        assert!(matches!(
            parse_windows_snapshot("not json"),
            Err(NetError::Parse)
        ));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn parses_an_nmcli_scan_and_dedupes_bssids() {
        let output = "*:Campus:80:WPA2\n :Campus:40:WPA2\n :Guest:55:--\n";
        let networks = parse_nmcli_networks(output);

        assert_eq!(networks.len(), 2);
        assert_eq!(networks[0].ssid, "Campus");
        assert_eq!(networks[0].signal, Some(80));
        assert!(networks[0].connected);
        assert_eq!(networks[1].ssid, "Guest");
        assert!(networks[1].security.is_none());
    }

    #[test]
    fn update_manifest_only_offers_newer_versions() {
        assert_eq!(
            update_from_manifest("0.2.2", r#"{"version":"0.2.3"}"#),
            Some(UpdateInfo {
                version: "0.2.3".to_string(),
                url: "https://github.com/TalibMushtaq/Konneva/releases/tag/v0.2.3".to_string(),
            })
        );
        assert!(update_from_manifest("0.2.3", r#"{"version":"0.2.3"}"#).is_none());
        assert!(update_from_manifest("0.2.3", r#"{"version":"0.2.2"}"#).is_none());
        assert!(update_from_manifest("0.2.3", r#"{"version":"not-semver"}"#).is_none());
        assert!(update_from_manifest("0.2.3", "not json").is_none());
    }

    #[test]
    fn parses_the_connected_ssid_from_netsh() {
        let output = "    Name                   : Wi-Fi\n    State                  : connected\n    SSID                   : Campus\n    BSSID                  : 00:11:22:33:44:55\n";
        assert_eq!(parse_netsh_ssid(output).as_deref(), Some("Campus"));
        assert!(parse_netsh_ssid("    State : disconnected\n").is_none());
    }

    #[test]
    fn decodes_utf16_powershell_output() {
        let text = r#"{"wifi":false}"#;
        let mut bytes = vec![0xFF, 0xFE];
        for unit in text.encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        assert_eq!(decode_windows_output(&bytes), text);
        assert_eq!(decode_windows_output(text.as_bytes()), text);
    }

    #[test]
    fn reconnect_guard_never_overrides_another_connected_wifi() {
        let other = WifiSnapshot {
            ssid: Some("Home Wi-Fi".to_string()),
            interface: "wlan0".to_string(),
            ..WifiSnapshot::default()
        };
        assert_eq!(
            reconnect_current_guard(Some(&other), "Campus"),
            Some(WifiReconnectResult::OtherNetworkConnected)
        );

        let unknown = WifiSnapshot {
            ssid: None,
            interface: "wlan0".to_string(),
            ..WifiSnapshot::default()
        };
        assert_eq!(
            reconnect_current_guard(Some(&unknown), "Campus"),
            Some(WifiReconnectResult::OtherNetworkConnected)
        );

        let campus = WifiSnapshot {
            ssid: Some("Campus".to_string()),
            interface: "wlan0".to_string(),
            ..WifiSnapshot::default()
        };
        assert_eq!(
            reconnect_current_guard(Some(&campus), "Campus"),
            Some(WifiReconnectResult::AlreadyConnected)
        );
        assert_eq!(reconnect_current_guard(None, "Campus"), None);
    }

    #[test]
    fn parses_windows_saved_profiles_and_their_ssids() {
        let profiles = "Profiles on interface Wi-Fi:\r\n\r\nGroup policy profiles (read only)\r\n---------------------------------\r\n    <None>\r\n\r\nUser profiles\r\n-----------------\r\n    All User Profile     : Campus\r\n    All User Profile     : Home Wi-Fi\r\n";
        assert_eq!(
            parse_netsh_profile_names(profiles),
            vec!["Campus".to_string(), "Home Wi-Fi".to_string()]
        );
        let profile = "Profile Campus on interface Wi-Fi:\r\n-----------------------------------------------------------------------\r\nSSID name              : \"Campus\"\r\n";
        assert_eq!(
            parse_netsh_profile_ssids(profile),
            vec!["Campus".to_string()]
        );
    }

    #[test]
    fn parses_a_netsh_scan_and_marks_the_connected_network() {
        let output = r#"SSID 1 : Campus
    Network type            : Infrastructure
    Authentication          : WPA2-Personal
    BSSID 1                 : 00:11:22:33:44:55
         Signal             : 82%
SSID 2 : Guest
    Network type            : Infrastructure
    Authentication          : Open
    BSSID 1                 : 00:11:22:33:44:66
         Signal             : 45%
"#;
        let networks = parse_netsh_networks(output, Some("Campus"));

        assert_eq!(networks.len(), 2);
        assert_eq!(networks[0].ssid, "Campus");
        assert_eq!(networks[0].signal, Some(82));
        assert_eq!(networks[0].security.as_deref(), Some("WPA2-Personal"));
        assert!(networks[0].connected);
        assert_eq!(networks[1].ssid, "Guest");
        assert!(!networks[1].connected);
    }
}
