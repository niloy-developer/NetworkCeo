//! Top-level NetworkManager daemon, DNS, and Checkpoint proxies.

use std::collections::HashMap;

use zbus::{ObjectPath, OwnedObjectPath, OwnedVariant, Variant, proxy};

/// Master NetworkManager daemon proxy (`/org/freedesktop/NetworkManager`).
#[proxy(
    interface = "org.freedesktop.NetworkManager",
    default_service = "org.freedesktop.NetworkManager",
    default_path = "/org/freedesktop/NetworkManager"
)]
pub trait NetworkManager {
    /// Reload configuration (`flags`: `0x0` all, `0x1` conf, `0x2` dns-rc, `0x4` dns-full).
    fn reload(&self, flags: u32) -> zbus::Result<()>;

    /// Get realized network device object paths.
    fn get_devices(&self) -> zbus::Result<Vec<OwnedObjectPath>>;

    /// Get both realized and placeholder network device object paths.
    fn get_all_devices(&self) -> zbus::Result<Vec<OwnedObjectPath>>;

    /// Lookup a device path by its IP interface name.
    fn get_device_by_ip_iface(&self, iface: &str) -> zbus::Result<OwnedObjectPath>;

    /// Activate an existing connection profile on a device (pass `"/"` for auto-selection).
    fn activate_connection(
        &self,
        connection: &ObjectPath<'_>,
        device: &ObjectPath<'_>,
        specific_object: &ObjectPath<'_>,
    ) -> zbus::Result<OwnedObjectPath>;

    /// Add a new connection from template settings and immediately activate it.
    fn add_and_activate_connection(
        &self,
        connection: HashMap<&str, HashMap<&str, &Variant<'_>>>,
        device: &ObjectPath<'_>,
        specific_object: &ObjectPath<'_>,
    ) -> zbus::Result<(OwnedObjectPath, OwnedObjectPath)>;

    /// Extended `AddAndActivateConnection` supporting `persist` and `bind-activation` options.
    #[allow(clippy::too_many_arguments)]
    fn add_and_activate_connection2(
        &self,
        connection: HashMap<&str, HashMap<&str, &Variant<'_>>>,
        device: &ObjectPath<'_>,
        specific_object: &ObjectPath<'_>,
        options: HashMap<&str, &Variant<'_>>,
    ) -> zbus::Result<(
        OwnedObjectPath,
        OwnedObjectPath,
        HashMap<String, OwnedVariant>,
    )>;

    /// Deactivate an active connection by object path.
    fn deactivate_connection(&self, active_connection: &ObjectPath<'_>) -> zbus::Result<()>;

    /// Suspend/resume tracking hook (do not invoke on cloud VMs over SSH).
    fn sleep(&self, sleep: bool) -> zbus::Result<()>;

    /// Globally enable or disable networking (`Enable(false)` drops all managed links).
    fn enable(&self, enable: bool) -> zbus::Result<()>;

    /// Query PolicyKit permission results (`"yes"`, `"auth"`, `"no"`).
    fn get_permissions(&self) -> zbus::Result<HashMap<String, String>>;

    /// Trigger an immediate connectivity check (`NMConnectivityState`).
    fn check_connectivity(&self) -> zbus::Result<u32>;

    /// Query daemon state via the D-Bus `state` method (renamed to avoid `State` property collision).
    #[zbus(name = "state")]
    fn get_state(&self) -> zbus::Result<u32>;

    /// Create a transactional configuration checkpoint across the specified device paths.
    fn checkpoint_create(
        &self,
        devices: &[&ObjectPath<'_>],
        rollback_timeout: u32,
        flags: u32,
    ) -> zbus::Result<OwnedObjectPath>;

    /// Destroy a checkpoint (accepting changes) or pass `"/"` to cancel all pending checkpoints.
    fn checkpoint_destroy(&self, checkpoint: &ObjectPath<'_>) -> zbus::Result<()>;

    /// Manually roll back a checkpoint before its timeout expires.
    fn checkpoint_rollback(
        &self,
        checkpoint: &ObjectPath<'_>,
    ) -> zbus::Result<HashMap<String, u32>>;

    /// Reset the automatic rollback timeout (`add_timeout` seconds from now, `0` disables).
    fn checkpoint_adjust_rollback_timeout(
        &self,
        checkpoint: &ObjectPath<'_>,
        add_timeout: u32,
    ) -> zbus::Result<()>;

    // --- Properties ---

    #[zbus(property)]
    fn devices(&self) -> zbus::Result<Vec<OwnedObjectPath>>;

    #[zbus(property)]
    fn all_devices(&self) -> zbus::Result<Vec<OwnedObjectPath>>;

    #[zbus(property)]
    fn checkpoints(&self) -> zbus::Result<Vec<OwnedObjectPath>>;

    #[zbus(property)]
    fn networking_enabled(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn wireless_enabled(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn set_wireless_enabled(&self, value: bool) -> zbus::Result<()>;

    #[zbus(property)]
    fn wireless_hardware_enabled(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn wwan_enabled(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn set_wwan_enabled(&self, value: bool) -> zbus::Result<()>;

    #[zbus(property)]
    fn wwan_hardware_enabled(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn radio_flags(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn active_connections(&self) -> zbus::Result<Vec<OwnedObjectPath>>;

    #[zbus(property)]
    fn primary_connection(&self) -> zbus::Result<OwnedObjectPath>;

    #[zbus(property)]
    fn primary_connection_type(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn metered(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn activating_connection(&self) -> zbus::Result<OwnedObjectPath>;

    #[zbus(property)]
    fn startup(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn version(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn version_info(&self) -> zbus::Result<Vec<u32>>;

    #[zbus(property)]
    fn capabilities(&self) -> zbus::Result<Vec<u32>>;

    #[zbus(property(emits_changed_signal = "false"))]
    fn state(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn connectivity(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn connectivity_check_available(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn connectivity_check_enabled(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn set_connectivity_check_enabled(&self, value: bool) -> zbus::Result<()>;

    #[zbus(property)]
    fn connectivity_check_uri(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn global_dns_configuration(&self) -> zbus::Result<HashMap<String, OwnedVariant>>;

    #[zbus(property)]
    fn set_global_dns_configuration(
        &self,
        value: HashMap<&str, Variant<'_>>,
    ) -> zbus::Result<()>;

    // --- Signals ---

    #[zbus(signal)]
    fn check_permissions(&self) -> zbus::Result<()>;

    #[zbus(signal)]
    fn state_changed(&self, state: u32) -> zbus::Result<()>;

    #[zbus(signal)]
    fn device_added(&self, device_path: ObjectPath<'_>) -> zbus::Result<()>;

    #[zbus(signal)]
    fn device_removed(&self, device_path: ObjectPath<'_>) -> zbus::Result<()>;
}

/// DNS configuration state proxy (`/org/freedesktop/NetworkManager/DnsManager`).
#[proxy(
    interface = "org.freedesktop.NetworkManager.DnsManager",
    default_service = "org.freedesktop.NetworkManager",
    default_path = "/org/freedesktop/NetworkManager/DnsManager"
)]
pub trait DnsManager {
    #[zbus(property)]
    fn mode(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn rc_manager(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn configuration(&self) -> zbus::Result<Vec<HashMap<String, OwnedVariant>>>;
}

/// Dynamic-path snapshot checkpoint proxy (`/org/freedesktop/NetworkManager/Checkpoint/*`).
#[proxy(
    interface = "org.freedesktop.NetworkManager.Checkpoint",
    default_service = "org.freedesktop.NetworkManager",
    assume_defaults = false
)]
pub trait Checkpoint {
    #[zbus(property)]
    fn devices(&self) -> zbus::Result<Vec<OwnedObjectPath>>;

    #[zbus(property)]
    fn created(&self) -> zbus::Result<i64>;

    #[zbus(property)]
    fn rollback_timeout(&self) -> zbus::Result<u32>;
}
