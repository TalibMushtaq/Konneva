#![cfg(target_os = "linux")]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use konneva_net::{WifiReconnectResult, reconnect_saved_network};

const TEST_DIR_ENV: &str = "KONNEVA_RECONNECT_TEST_DIR";

#[test]
fn reconnect_cancels_when_wifi_changes_during_saved_profile_lookup() {
    if std::env::var_os(TEST_DIR_ENV).is_some() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let result = runtime
            .block_on(reconnect_saved_network("Campus", "wlan0"))
            .unwrap();
        assert_eq!(result, WifiReconnectResult::OtherNetworkConnected);
        return;
    }

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "konneva-reconnect-{}-{timestamp}",
        std::process::id()
    ));
    fs::create_dir(&dir).unwrap();
    let nmcli = dir.join("nmcli");
    fs::write(
        &nmcli,
        r#"#!/bin/sh
case "$*" in
    '-t -f DEVICE,TYPE,STATE,CONNECTION device status')
        if [ -e "$KONNEVA_RECONNECT_TEST_DIR/joined" ]; then
            echo 'wlan0:wifi:connected:Other Wi-Fi'
        else
            echo 'wlan0:wifi:disconnected:'
        fi ;;
    '-t -f IN-USE,SSID,SIGNAL,SECURITY device wifi list --rescan yes')
        echo ':Campus:90:WPA2' ;;
    '-t -f UUID,TYPE connection show')
        echo 'saved-profile:802-11-wireless' ;;
    '-t -f 802-11-wireless.ssid connection show uuid saved-profile')
        : > "$KONNEVA_RECONNECT_TEST_DIR/joined"
        echo '802-11-wireless.ssid:Campus' ;;
    '-t -f ACTIVE,SSID dev wifi')
        echo 'yes:Other Wi-Fi' ;;
    '-t -f IP4.ADDRESS,IP4.GATEWAY device show wlan0')
        echo 'IP4.ADDRESS[1]:192.0.2.10/24'
        echo 'IP4.GATEWAY:192.0.2.1' ;;
    '-t -f TYPE,NAME,DEVICE connection show --active')
        echo '802-11-wireless:Other Wi-Fi:wlan0' ;;
    '-w 20 connection up uuid saved-profile ifname wlan0')
        : > "$KONNEVA_RECONNECT_TEST_DIR/activation-attempted" ;;
    *) exit 99 ;;
esac
"#,
    )
    .unwrap();
    fs::set_permissions(&nmcli, fs::Permissions::from_mode(0o700)).unwrap();

    // Isolate the command path from the test runner and the host's NetworkManager.
    let output = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "reconnect_cancels_when_wifi_changes_during_saved_profile_lookup",
        ])
        .env("PATH", &dir)
        .env(TEST_DIR_ENV, &dir)
        .output()
        .unwrap();
    let activation_attempted = dir.join("activation-attempted").exists();
    fs::remove_dir_all(&dir).unwrap();

    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        !activation_attempted,
        "activation issued after foreign Wi-Fi joined"
    );
}
