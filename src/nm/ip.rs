//! IPv4, IPv6, and DHCP runtime configuration proxies.

use std::collections::HashMap;

use zbus::{OwnedVariant, proxy};

/// Dynamic-path IPv4 runtime configuration proxy (`/org/freedesktop/NetworkManager/IP4Config/*`).
#[proxy(
    interface = "org.freedesktop.NetworkManager.IP4Config",
    default_service = "org.freedesktop.NetworkManager",
    assume_defaults = false
)]
pub trait Ip4Config {
    #[zbus(property)]
    fn address_data(&self) -> zbus::Result<Vec<HashMap<String, OwnedVariant>>>;

    #[zbus(property)]
    fn gateway(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn route_data(&self) -> zbus::Result<Vec<HashMap<String, OwnedVariant>>>;

    #[zbus(property)]
    fn nameserver_data(&self) -> zbus::Result<Vec<HashMap<String, OwnedVariant>>>;

    #[zbus(property)]
    fn domains(&self) -> zbus::Result<Vec<String>>;

    #[zbus(property)]
    fn searches(&self) -> zbus::Result<Vec<String>>;

    #[zbus(property)]
    fn dns_options(&self) -> zbus::Result<Vec<String>>;

    #[zbus(property)]
    fn dns_priority(&self) -> zbus::Result<i32>;
}

/// Dynamic-path IPv6 runtime configuration proxy (`/org/freedesktop/NetworkManager/IP6Config/*`).
#[proxy(
    interface = "org.freedesktop.NetworkManager.IP6Config",
    default_service = "org.freedesktop.NetworkManager",
    assume_defaults = false
)]
pub trait Ip6Config {
    #[zbus(property)]
    fn address_data(&self) -> zbus::Result<Vec<HashMap<String, OwnedVariant>>>;

    #[zbus(property)]
    fn gateway(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn route_data(&self) -> zbus::Result<Vec<HashMap<String, OwnedVariant>>>;

    #[zbus(property)]
    fn nameservers(&self) -> zbus::Result<Vec<Vec<u8>>>;

    #[zbus(property)]
    fn domains(&self) -> zbus::Result<Vec<String>>;

    #[zbus(property)]
    fn searches(&self) -> zbus::Result<Vec<String>>;

    #[zbus(property)]
    fn dns_options(&self) -> zbus::Result<Vec<String>>;

    #[zbus(property)]
    fn dns_priority(&self) -> zbus::Result<i32>;
}

/// Dynamic-path IPv4 DHCP options proxy (`/org/freedesktop/NetworkManager/DHCP4Config/*`).
#[proxy(
    interface = "org.freedesktop.NetworkManager.DHCP4Config",
    default_service = "org.freedesktop.NetworkManager",
    assume_defaults = false
)]
pub trait Dhcp4Config {
    #[zbus(property)]
    fn options(&self) -> zbus::Result<HashMap<String, OwnedVariant>>;
}

/// Dynamic-path IPv6 DHCP options proxy (`/org/freedesktop/NetworkManager/DHCP6Config/*`).
#[proxy(
    interface = "org.freedesktop.NetworkManager.DHCP6Config",
    default_service = "org.freedesktop.NetworkManager",
    assume_defaults = false
)]
pub trait Dhcp6Config {
    #[zbus(property)]
    fn options(&self) -> zbus::Result<HashMap<String, OwnedVariant>>;
}
