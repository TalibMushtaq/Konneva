//! Direct NetworkManager D-Bus backend.
//!
//! This is an alternative to the `nmcli` backend behind the same
//! [`WifiMonitor`] trait. It reads only NetworkManager properties and signals;
//! it never changes a connection.

use std::net::Ipv4Addr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use futures_util::TryStreamExt;
use konneva_types::{SafeMsg, WifiSnapshot};
use tokio::sync::mpsc::UnboundedSender;
use zbus::Connection;
use zbus::MatchRule;
use zbus::MessageStream;
use zbus::proxy::Proxy;
use zbus::zvariant::OwnedObjectPath;

use crate::{MonitorHandle, NetError, WifiMonitor, WifiMonitorEvent, emit_wifi};

const NM_DEST: &str = "org.freedesktop.NetworkManager";
const NM_PATH: &str = "/org/freedesktop/NetworkManager";
const NM_IFACE: &str = "org.freedesktop.NetworkManager";
const DEVICE_IFACE: &str = "org.freedesktop.NetworkManager.Device";
const WIRELESS_IFACE: &str = "org.freedesktop.NetworkManager.Device.Wireless";
const AP_IFACE: &str = "org.freedesktop.NetworkManager.AccessPoint";
const ACTIVE_IFACE: &str = "org.freedesktop.NetworkManager.Connection.Active";
const IP4_IFACE: &str = "org.freedesktop.NetworkManager.IP4Config";
const DEVICE_TYPE_WIFI: u32 = 2;
const DEVICE_STATE_ACTIVATED: u32 = 100;

/// Direct NetworkManager D-Bus Wi-Fi monitor.
#[derive(Clone, Default)]
pub struct NetworkManagerDbusMonitor;

#[async_trait]
impl WifiMonitor for NetworkManagerDbusMonitor {
    async fn start(
        &self,
        tx: UnboundedSender<WifiMonitorEvent>,
    ) -> Result<MonitorHandle, NetError> {
        let connection = Connection::system()
            .await
            .map_err(|_| NetError::Unavailable)?;
        let last = Arc::new(Mutex::new(None::<Option<WifiSnapshot>>));

        match snapshot_dbus(&connection).await {
            Ok(snapshot) => emit_wifi(&tx, &last, snapshot),
            Err(error) => {
                let _ = tx.send(WifiMonitorEvent::Unavailable(SafeMsg::new(
                    error.to_string(),
                )));
            }
        }

        let signal_connection = connection.clone();
        let signal_tx = tx.clone();
        let signal_last = last.clone();
        let signals = tokio::spawn(async move {
            signal_loop(signal_connection, signal_tx, signal_last).await;
        });

        let poll_connection = connection;
        let poll_tx = tx;
        let poll_last = last;
        let poller = tokio::spawn(async move {
            poll_loop(poll_connection, poll_tx, poll_last).await;
        });

        Ok(MonitorHandle {
            tasks: vec![signals, poller],
        })
    }

    async fn snapshot(&self) -> Result<Option<WifiSnapshot>, NetError> {
        let connection = Connection::system()
            .await
            .map_err(|_| NetError::Unavailable)?;
        snapshot_dbus(&connection).await
    }
}

async fn signal_loop(
    connection: Connection,
    tx: UnboundedSender<WifiMonitorEvent>,
    last: Arc<Mutex<Option<Option<WifiSnapshot>>>>,
) {
    let rule = match MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface(DEVICE_IFACE)
    {
        Ok(rule) => rule.build(),
        Err(_) => return,
    };

    let Ok(mut stream) = MessageStream::for_match_rule(rule, &connection, Some(32)).await else {
        return;
    };

    while let Ok(Some(_message)) = stream.try_next().await {
        if let Ok(snapshot) = snapshot_dbus(&connection).await {
            emit_wifi(&tx, &last, snapshot);
        }
    }
}

async fn poll_loop(
    connection: Connection,
    tx: UnboundedSender<WifiMonitorEvent>,
    last: Arc<Mutex<Option<Option<WifiSnapshot>>>>,
) {
    let mut interval = tokio::time::interval(Duration::from_secs(15));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    loop {
        interval.tick().await;
        match snapshot_dbus(&connection).await {
            Ok(snapshot) => emit_wifi(&tx, &last, snapshot),
            Err(error) => {
                let _ = tx.send(WifiMonitorEvent::Unavailable(SafeMsg::new(
                    error.to_string(),
                )));
            }
        }
    }
}

async fn snapshot_dbus(connection: &Connection) -> Result<Option<WifiSnapshot>, NetError> {
    let nm = proxy(connection, NM_PATH, NM_IFACE).await?;
    let devices: Vec<OwnedObjectPath> = nm
        .call("GetDevices", &())
        .await
        .map_err(|_| NetError::Parse)?;

    let mut wifi: Option<(OwnedObjectPath, String)> = None;
    let mut vpn_active = false;
    let mut default_device: Option<OwnedObjectPath> = None;

    for path in &devices {
        let device = proxy(connection, path.as_str(), DEVICE_IFACE).await?;

        if let Ok(active_path) = device
            .get_property::<OwnedObjectPath>("ActiveConnection")
            .await
            && active_path.as_str() != "/"
        {
            let active = proxy(connection, active_path.as_str(), ACTIVE_IFACE).await?;
            let vpn = active.get_property::<bool>("Vpn").await.unwrap_or(false);
            let connection_type = active
                .get_property::<String>("Type")
                .await
                .unwrap_or_default();
            if vpn || matches!(connection_type.as_str(), "vpn" | "wireguard") {
                vpn_active = true;
            }
            if active
                .get_property::<bool>("Default")
                .await
                .unwrap_or(false)
            {
                default_device = Some(path.clone());
            }
        }

        let device_type = device.get_property::<u32>("DeviceType").await.unwrap_or(0);
        if device_type == DEVICE_TYPE_WIFI {
            let state = device.get_property::<u32>("State").await.unwrap_or(0);
            if state == DEVICE_STATE_ACTIVATED {
                let interface = device
                    .get_property::<String>("Interface")
                    .await
                    .unwrap_or_default();
                wifi = Some((path.clone(), interface));
            }
        }
    }

    let Some((device_path, interface)) = wifi else {
        return Ok(None);
    };

    let device = proxy(connection, device_path.as_str(), DEVICE_IFACE).await?;
    let (ipv4, gateway) = match device.get_property::<OwnedObjectPath>("Ip4Config").await {
        Ok(path) if path.as_str() != "/" => {
            let ip4 = proxy(connection, path.as_str(), IP4_IFACE).await?;
            let addresses: Vec<Vec<u32>> = ip4.get_property("Addresses").await.unwrap_or_default();
            let address = addresses.first().and_then(|parts| {
                if parts.len() >= 2 {
                    Some(nm_address(parts[0]))
                } else {
                    None
                }
            });
            let gateway = ip4
                .get_property::<String>("Gateway")
                .await
                .ok()
                .and_then(|value| value.parse().ok());
            (address, gateway)
        }
        _ => (None, None),
    };

    let wireless = proxy(connection, device_path.as_str(), WIRELESS_IFACE).await?;
    let ssid = match wireless
        .get_property::<OwnedObjectPath>("ActiveAccessPoint")
        .await
    {
        Ok(path) if path.as_str() != "/" => {
            let ap = proxy(connection, path.as_str(), AP_IFACE).await?;
            let bytes = ap.get_property::<Vec<u8>>("Ssid").await.unwrap_or_default();
            String::from_utf8(bytes)
                .ok()
                .filter(|ssid| !ssid.is_empty())
        }
        _ => None,
    };

    Ok(Some(WifiSnapshot {
        ssid,
        ipv4,
        gateway,
        interface,
        is_default_route: default_device.as_ref() == Some(&device_path),
        vpn_active,
    }))
}

async fn proxy(
    connection: &Connection,
    path: &str,
    interface: &str,
) -> Result<Proxy<'static>, NetError> {
    Proxy::new(
        connection,
        NM_DEST.to_string(),
        path.to_string(),
        interface.to_string(),
    )
    .await
    .map_err(|_| NetError::Parse)
}

fn nm_address(value: u32) -> Ipv4Addr {
    // NetworkManager exposes Addresses as a little-endian u32 on the wire.
    Ipv4Addr::from(u32::from_be(value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_networkmanager_address_order() {
        assert_eq!(nm_address(1_015_982_272), Ipv4Addr::new(192, 168, 142, 60));
    }

    #[tokio::test]
    #[ignore = "requires the system NetworkManager D-Bus service"]
    async fn live_dbus_snapshot() {
        let monitor = NetworkManagerDbusMonitor;
        let snapshot = monitor
            .snapshot()
            .await
            .expect("snapshot")
            .expect("active Wi-Fi");
        println!(
            "interface={} ssid_present={} ip_present={} gateway_present={} default_route={} vpn={}",
            snapshot.interface,
            snapshot.ssid.is_some(),
            snapshot.ipv4.is_some(),
            snapshot.gateway.is_some(),
            snapshot.is_default_route,
            snapshot.vpn_active
        );
    }

    #[tokio::test]
    #[ignore = "requires NetworkManager/nmcli and an active Wi-Fi connection"]
    async fn dbus_and_nmcli_snapshots_agree() {
        use crate::{LinuxNmcliMonitor, WifiMonitor};

        let dbus = NetworkManagerDbusMonitor
            .snapshot()
            .await
            .expect("dbus snapshot")
            .expect("active Wi-Fi");
        let nmcli = LinuxNmcliMonitor
            .snapshot()
            .await
            .expect("nmcli snapshot")
            .expect("active Wi-Fi");

        assert_eq!(dbus.interface, nmcli.interface);
        assert_eq!(dbus.ssid, nmcli.ssid);
        assert_eq!(dbus.ipv4, nmcli.ipv4);
        assert_eq!(dbus.gateway, nmcli.gateway);
        assert_eq!(dbus.is_default_route, nmcli.is_default_route);
        assert_eq!(dbus.vpn_active, nmcli.vpn_active);
    }

    #[tokio::test]
    #[ignore = "requires the system NetworkManager D-Bus service"]
    async fn dbus_monitor_emits_initial_snapshot_and_stops() {
        use crate::{WifiMonitor, WifiMonitorEvent};
        use tokio::sync::mpsc;

        let (tx, mut rx) = mpsc::unbounded_channel();
        let handle = NetworkManagerDbusMonitor
            .start(tx)
            .await
            .expect("monitor starts");

        let event = tokio::time::timeout(Duration::from_secs(2), rx.recv())
            .await
            .expect("initial event")
            .expect("channel open");
        assert!(matches!(event, WifiMonitorEvent::Changed(_)));

        handle.stop().await;
    }
}
