//! Network device, telemetry, wired, wireless, and access point proxies.

use std::collections::HashMap;

use zbus::{ObjectPath, OwnedObjectPath, OwnedVariant, Variant, proxy};

use super::settings::SettingsMap;

/// Base network device proxy (`/org/freedesktop/NetworkManager/Devices/*`).
#[proxy(
    interface = "org.freedesktop.NetworkManager.Device",
    default_service = "org.freedesktop.NetworkManager",
    assume_defaults = false
)]
pub trait Device {
    #[zbus(property)]
    fn udi(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn path(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn interface(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn ip_interface(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn driver(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn driver_version(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn firmware_version(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn capabilities(&self) -> zbus::Result<u32>;

    #[zbus(property(emits_changed_signal = "false"))]
    fn state(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn state_reason(&self) -> zbus::Result<(u32, u32)>;

    #[zbus(property)]
    fn active_connection(&self) -> zbus::Result<OwnedObjectPath>;

    #[zbus(property)]
    fn ip4_config(&self) -> zbus::Result<OwnedObjectPath>;

    #[zbus(property)]
    fn dhcp4_config(&self) -> zbus::Result<OwnedObjectPath>;

    #[zbus(property)]
    fn ip6_config(&self) -> zbus::Result<OwnedObjectPath>;

    #[zbus(property)]
    fn dhcp6_config(&self) -> zbus::Result<OwnedObjectPath>;

    #[zbus(property)]
    fn managed(&self) -> zbus::Result<bool>;

    /// Legacy `Managed` property setter (compatible with all NetworkManager versions).
    #[zbus(property)]
    fn set_managed(&self, value: bool) -> zbus::Result<()>;

    #[zbus(property)]
    fn autoconnect(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn set_autoconnect(&self, value: bool) -> zbus::Result<()>;

    #[zbus(property)]
    fn firmware_missing(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn nm_plugin_missing(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn device_type(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn available_connections(&self) -> zbus::Result<Vec<OwnedObjectPath>>;

    #[zbus(property)]
    fn physical_port_id(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn mtu(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn metered(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn lldp_neighbors(&self) -> zbus::Result<Vec<HashMap<String, OwnedVariant>>>;

    #[zbus(property)]
    fn real(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn ip4_connectivity(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn ip6_connectivity(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn interface_flags(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn hw_address(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn ports(&self) -> zbus::Result<Vec<OwnedObjectPath>>;

    /// Update the live applied configuration on the device without deactivating it.
    fn reapply(
        &self,
        connection: HashMap<&str, HashMap<&str, &Variant<'_>>>,
        version_id: u64,
        flags: u32,
    ) -> zbus::Result<()>;

    /// Retrieve the connection snapshot currently applied to the device.
    fn get_applied_connection(&self, flags: u32) -> zbus::Result<(SettingsMap, u64)>;

    /// Disconnect the device and prevent immediate auto-reconnection.
    fn disconnect(&self) -> zbus::Result<()>;

    /// Delete a software device from NetworkManager and the kernel.
    fn delete(&self) -> zbus::Result<()>;

    /// Set the managed state of the device (`NMDeviceManaged` + `NMDeviceManagedFlags`, NM 1.58+).
    #[zbus(name = "SetManaged")]
    fn set_managed_v2(&self, managed: u32, flags: u32) -> zbus::Result<()>;

    #[zbus(signal)]
    fn state_changed(&self, new_state: u32, old_state: u32, reason: u32) -> zbus::Result<()>;
}

/// Real-time device byte counter telemetry proxy (`org.freedesktop.NetworkManager.Device.Statistics`).
#[proxy(
    interface = "org.freedesktop.NetworkManager.Device.Statistics",
    default_service = "org.freedesktop.NetworkManager",
    assume_defaults = false
)]
pub trait DeviceStatistics {
    #[zbus(property)]
    fn refresh_rate_ms(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn set_refresh_rate_ms(&self, value: u32) -> zbus::Result<()>;

    #[zbus(property)]
    fn tx_bytes(&self) -> zbus::Result<u64>;

    #[zbus(property)]
    fn rx_bytes(&self) -> zbus::Result<u64>;
}

/// Wired Ethernet device proxy (`org.freedesktop.NetworkManager.Device.Wired`).
#[proxy(
    interface = "org.freedesktop.NetworkManager.Device.Wired",
    default_service = "org.freedesktop.NetworkManager",
    assume_defaults = false
)]
pub trait DeviceWired {
    #[zbus(property)]
    fn hw_address(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn perm_hw_address(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn speed(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn carrier(&self) -> zbus::Result<bool>;
}

/// 802.11 Wi-Fi device proxy (`org.freedesktop.NetworkManager.Device.Wireless`).
#[proxy(
    interface = "org.freedesktop.NetworkManager.Device.Wireless",
    default_service = "org.freedesktop.NetworkManager",
    assume_defaults = false
)]
pub trait DeviceWireless {
    /// Get all visible and hidden access point paths discovered by this interface.
    fn get_all_access_points(&self) -> zbus::Result<Vec<OwnedObjectPath>>;

    /// Request a Wi-Fi scan (pass empty map or `{"ssids": aay}` for targeted hidden SSID probes).
    fn request_scan(&self, options: HashMap<&str, &Variant<'_>>) -> zbus::Result<()>;

    #[zbus(property)]
    fn hw_address(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn perm_hw_address(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn mode(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn bitrate(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn access_points(&self) -> zbus::Result<Vec<OwnedObjectPath>>;

    #[zbus(property)]
    fn active_access_point(&self) -> zbus::Result<OwnedObjectPath>;

    #[zbus(property)]
    fn wireless_capabilities(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn last_scan(&self) -> zbus::Result<i64>;

    #[zbus(signal)]
    fn access_point_added(&self, access_point: ObjectPath<'_>) -> zbus::Result<()>;

    #[zbus(signal)]
    fn access_point_removed(&self, access_point: ObjectPath<'_>) -> zbus::Result<()>;
}

/// 802.11 Access Point proxy (`/org/freedesktop/NetworkManager/AccessPoint/*`).
#[proxy(
    interface = "org.freedesktop.NetworkManager.AccessPoint",
    default_service = "org.freedesktop.NetworkManager",
    assume_defaults = false
)]
pub trait AccessPoint {
    #[zbus(property)]
    fn flags(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn wpa_flags(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn rsn_flags(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn ssid(&self) -> zbus::Result<Vec<u8>>;

    #[zbus(property)]
    fn frequency(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn hw_address(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn mode(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn max_bitrate(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn bandwidth(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn strength(&self) -> zbus::Result<u8>;

    #[zbus(property)]
    fn last_seen(&self) -> zbus::Result<i32>;
}
