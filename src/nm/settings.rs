//! NetworkManager Settings and Connection profile proxies.

use std::collections::HashMap;

use zbus::{ObjectPath, OwnedObjectPath, OwnedVariant, Variant, proxy};

/// Owned connection settings dictionary (`a{sa{sv}}`), as returned by `GetSettings` / `GetSecrets`.
pub type SettingsMap = HashMap<String, HashMap<String, OwnedVariant>>;

/// NetworkManager Settings manager proxy (`/org/freedesktop/NetworkManager/Settings`).
#[proxy(
    interface = "org.freedesktop.NetworkManager.Settings",
    default_service = "org.freedesktop.NetworkManager",
    default_path = "/org/freedesktop/NetworkManager/Settings"
)]
pub trait Settings {
    /// List object paths of all saved connection profiles.
    fn list_connections(&self) -> zbus::Result<Vec<OwnedObjectPath>>;

    /// Find a connection profile object path by its UUID.
    fn get_connection_by_uuid(&self, uuid: &str) -> zbus::Result<OwnedObjectPath>;

    /// Add a new connection profile and save it to persistent storage.
    fn add_connection(
        &self,
        connection: HashMap<&str, HashMap<&str, &Variant<'_>>>,
    ) -> zbus::Result<OwnedObjectPath>;

    /// Add a new connection profile in memory only (until `Save` is called).
    fn add_connection_unsaved(
        &self,
        connection: HashMap<&str, HashMap<&str, &Variant<'_>>>,
    ) -> zbus::Result<OwnedObjectPath>;

    /// Add a new connection profile with explicit `NMSettingsAddConnection2Flags` and options.
    fn add_connection2(
        &self,
        settings: HashMap<&str, HashMap<&str, &Variant<'_>>>,
        flags: u32,
        args: HashMap<&str, &Variant<'_>>,
    ) -> zbus::Result<(OwnedObjectPath, HashMap<String, OwnedVariant>)>;

    /// Load or reload specific keyfile/ifcfg filenames from disk.
    fn load_connections(&self, filenames: &[&str]) -> zbus::Result<(bool, Vec<String>)>;

    /// Reload all connection profiles from disk.
    fn reload_connections(&self) -> zbus::Result<bool>;

    /// Persist a new system hostname.
    fn save_hostname(&self, hostname: &str) -> zbus::Result<()>;

    // --- Properties ---

    #[zbus(property)]
    fn connections(&self) -> zbus::Result<Vec<OwnedObjectPath>>;

    #[zbus(property)]
    fn hostname(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn can_modify(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn version_id(&self) -> zbus::Result<u64>;

    // --- Signals ---

    #[zbus(signal)]
    fn new_connection(&self, connection: ObjectPath<'_>) -> zbus::Result<()>;

    #[zbus(signal)]
    fn connection_removed(&self, connection: ObjectPath<'_>) -> zbus::Result<()>;
}

/// Dynamic-path Connection profile proxy (`/org/freedesktop/NetworkManager/Settings/*`).
#[proxy(
    interface = "org.freedesktop.NetworkManager.Settings.Connection",
    default_service = "org.freedesktop.NetworkManager",
    assume_defaults = false
)]
pub trait Connection {
    /// Replace all connection settings & secrets and persist to disk.
    fn update(&self, properties: HashMap<&str, HashMap<&str, &Variant<'_>>>) -> zbus::Result<()>;

    /// Replace all connection settings in memory without saving to disk.
    fn update_unsaved(
        &self,
        properties: HashMap<&str, HashMap<&str, &Variant<'_>>>,
    ) -> zbus::Result<()>;

    /// Delete this connection profile.
    fn delete(&self) -> zbus::Result<()>;

    /// Retrieve connection settings (`a{sa{sv}}`, excluding secrets).
    fn get_settings(&self) -> zbus::Result<SettingsMap>;

    /// Retrieve secrets for a specific setting section (e.g. `"802-11-wireless-security"`).
    fn get_secrets(&self, setting_name: &str) -> zbus::Result<SettingsMap>;

    /// Clear all stored secrets for this connection profile.
    fn clear_secrets(&self) -> zbus::Result<()>;

    /// Persist an unsaved/dirty connection profile to disk.
    fn save(&self) -> zbus::Result<()>;

    /// Granularly update connection settings with `NMSettingsUpdate2Flags` and optional `args`.
    fn update2(
        &self,
        settings: HashMap<&str, HashMap<&str, &Variant<'_>>>,
        flags: u32,
        args: HashMap<&str, &Variant<'_>>,
    ) -> zbus::Result<HashMap<String, OwnedVariant>>;

    // --- Properties ---

    #[zbus(property)]
    fn unsaved(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn flags(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn filename(&self) -> zbus::Result<String>;

    /// Monotonically incremented profile version counter for optimistic concurrency (NM 1.44+).
    #[zbus(property)]
    fn version_id(&self) -> zbus::Result<u64>;

    // --- Signals ---

    #[zbus(signal)]
    fn updated(&self) -> zbus::Result<()>;

    #[zbus(signal)]
    fn removed(&self) -> zbus::Result<()>;
}
