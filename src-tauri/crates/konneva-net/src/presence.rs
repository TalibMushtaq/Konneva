//! Anonymous presence heartbeat for the public usage gauge.
//!
//! Only a random install ID, platform and version are sent. Credentials,
//! SSIDs, portal addresses and browsing data never enter this module. The
//! heartbeat is best-effort: a failed request must never affect login.

use std::time::Duration;

pub const DEFAULT_PRESENCE_URL: &str = "https://konneva.vercel.app/api/presence";

/// Sends one presence update. Returns `false` on any network/HTTP failure so
/// callers can ignore it without logging a user-visible error.
pub async fn send_presence(install_id: &str, platform: &str, version: &str, active: bool) -> bool {
    if install_id.trim().is_empty() {
        return false;
    }

    let url =
        std::env::var("KONNEVA_STATS_URL").unwrap_or_else(|_| DEFAULT_PRESENCE_URL.to_string());
    let body = serde_json::json!({
        "installId": install_id,
        "platform": platform,
        "version": version,
        "active": active,
    })
    .to_string();

    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
    {
        Ok(client) => client,
        Err(_) => return false,
    };

    match client
        .post(url)
        .header("content-type", "application/json")
        .body(body)
        .send()
        .await
    {
        Ok(response) => response.status().is_success(),
        Err(_) => false,
    }
}
