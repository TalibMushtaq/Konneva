//! End-to-end login tests against the local synthetic Sophos portal.
//!
//! These tests never touch the real college portal. The Python mock server is
//! started on an ephemeral loopback port, and the guarded client uses its
//! loopback-only test flag.

use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use konneva_net::{GuardedClientConfig, GuardedHttpClient};
use konneva_provider_api::{LoginContext, LoginResult, PortalHttp, PortalProvider};
use konneva_provider_sophos::SophosProvider;
use konneva_types::{Credentials, ProviderConfig, WifiSnapshot};
use serde_json::json;
use url::Url;

struct MockPortal {
    child: Child,
}

impl Drop for MockPortal {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn start_mock_portal() -> Option<(MockPortal, u16)> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).ok()?;
    let port = listener.local_addr().ok()?.port();
    drop(listener);

    let script = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("tools")
        .join("mock-portal")
        .join("mock_portal.py");

    let child = Command::new("python3")
        .arg(script)
        .arg("--port")
        .arg(port.to_string())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;

    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if TcpStream::connect(("127.0.0.1", port)).is_ok() {
            return Some((MockPortal { child }, port));
        }
        std::thread::sleep(Duration::from_millis(50));
    }

    let mut child = child;
    let _ = child.kill();
    let _ = child.wait();
    None
}

fn provider_config(port: u16) -> ProviderConfig {
    let mut map = serde_json::Map::new();
    map.insert("portalHost".to_string(), json!("127.0.0.1"));
    map.insert("portalPort".to_string(), json!(port));
    ProviderConfig(map)
}

fn guarded_client(config: &ProviderConfig) -> GuardedHttpClient {
    let mut client_config =
        GuardedClientConfig::new(Ipv4Addr::LOCALHOST, SophosProvider.guard_rules(config));
    // Loopback is allowed only for this local integration test.
    client_config.allow_loopback = true;
    GuardedHttpClient::new(client_config).expect("guarded client builds")
}

async fn login(port: u16, username: &str, password: &str) -> LoginResult {
    let config = provider_config(port);
    let context = LoginContext {
        config,
        snapshot: WifiSnapshot {
            ssid: Some("MOCK_SSID".to_string()),
            ipv4: Some(Ipv4Addr::LOCALHOST),
            gateway: Some(Ipv4Addr::LOCALHOST),
            interface: "lo".to_string(),
            is_default_route: true,
            vpn_active: false,
        },
        portal_url: Url::parse(&format!("http://127.0.0.1:{port}/")).expect("valid URL"),
        http: Arc::new(guarded_client(&provider_config(port))) as Arc<dyn PortalHttp>,
        now_ms: 1_700_000_000_000,
    };

    SophosProvider
        .login(&context, &Credentials::new(username, password))
        .await
}

#[tokio::test]
async fn guarded_client_and_provider_cover_the_mock_portal() {
    let Some((_portal, port)) = start_mock_portal() else {
        eprintln!("skipping: python3 or the mock portal is unavailable");
        return;
    };

    assert_eq!(
        login(port, "student", "correct-horse").await,
        LoginResult::Success
    );
    assert_eq!(
        login(port, "student", "wrong-password").await,
        LoginResult::InvalidCredentials
    );
    assert_eq!(
        login(port, "limit", "anything").await,
        LoginResult::SessionLimitReached
    );
    assert!(matches!(
        login(port, "data", "anything").await,
        LoginResult::AccountBlocked(_)
    ));
    assert!(matches!(
        login(port, "unexpected", "anything").await,
        LoginResult::Unexpected(_)
    ));
}
