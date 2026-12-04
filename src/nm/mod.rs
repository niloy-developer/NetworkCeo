//! Pruned NetworkManager D-Bus proxy layer (`zbus` v6) and official `u32` enums/bitflags.

use std::fmt;

use bitflags::bitflags;

pub mod active;
pub mod devices;
pub mod ip;
pub mod manager;
pub mod settings;

// pub use active::ActiveConnectionProxy;
// pub use devices::{
//     AccessPointProxy, DeviceProxy, DeviceStatisticsProxy, DeviceWiredProxy, DeviceWirelessProxy,
// };
// pub use ip::{Dhcp4ConfigProxy, Dhcp6ConfigProxy, Ip4ConfigProxy, Ip6ConfigProxy};
// pub use manager::{CheckpointProxy, DnsManagerProxy, NetworkManagerProxy};
// pub use settings::{ConnectionProxy, SettingsMap, SettingsProxy};

macro_rules! nm_u32_enum {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $(
                $(#[$vmeta:meta])*
                $variant:ident = $val:expr => $label:expr
            ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[repr(u32)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $(
                $(#[$vmeta])*
                $variant = $val,
            )+
        }

        impl $name {
            /// Convert from raw D-Bus `u32` value, returning `None` if unknown.
            pub const fn from_u32(val: u32) -> Option<Self> {
                match val {
                    $($val => Some(Self::$variant),)+
                    _ => None,
                }
            }

            /// Human-readable label for display.
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $label,)+
                }
            }
        }

        impl TryFrom<u32> for $name {
            type Error = u32;

            fn try_from(value: u32) -> Result<Self, Self::Error> {
                Self::from_u32(value).ok_or(value)
            }
        }

        impl From<$name> for u32 {
            fn from(value: $name) -> Self {
                value as u32
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

nm_u32_enum! {
    /// Overall NetworkManager daemon state (`NMState`).
    pub enum NmState {
        Unknown = 0 => "unknown",
        /// Also corresponds to deprecated `NM_STATE_ASLEEP` (10).
        Disabled = 10 => "disabled",
        Disconnected = 20 => "disconnected",
        Disconnecting = 30 => "disconnecting",
        Connecting = 40 => "connecting",
        ConnectedLocal = 50 => "connected (local)",
        ConnectedSite = 60 => "connected (site)",
        ConnectedGlobal = 70 => "connected (global)",
    }
}

nm_u32_enum! {
    /// Network connectivity check state (`NMConnectivityState`).
    pub enum NmConnectivityState {
        Unknown = 0 => "unknown",
        None = 1 => "none",
        Portal = 2 => "portal",
        Limited = 3 => "limited",
        Full = 4 => "full",
    }
}

nm_u32_enum! {
    /// General hardware/virtual device type (`NMDeviceType`).
    pub enum NmDeviceType {
        Unknown = 0 => "unknown",
        Ethernet = 1 => "ethernet",
        Wifi = 2 => "wifi",
        Unused1 = 3 => "unused1",
        Unused2 = 4 => "unused2",
        Bluetooth = 5 => "bluetooth",
        OlpcMesh = 6 => "olpc-mesh",
        Wimax = 7 => "wimax",
        Modem = 8 => "modem",
        Infiniband = 9 => "infiniband",
        Bond = 10 => "bond",
        Vlan = 11 => "vlan",
        Adsl = 12 => "adsl",
        Bridge = 13 => "bridge",
        Generic = 14 => "generic",
        Team = 15 => "team",
        Tun = 16 => "tun",
        IpTunnel = 17 => "ip-tunnel",
        Macvlan = 18 => "macvlan",
        Vxlan = 19 => "vxlan",
        Veth = 20 => "veth",
        Macsec = 21 => "macsec",
        Dummy = 22 => "dummy",
        Ppp = 23 => "ppp",
        OvsInterface = 24 => "ovs-interface",
        OvsPort = 25 => "ovs-port",
        OvsBridge = 26 => "ovs-bridge",
        Wpan = 27 => "wpan",
        SixLowpan = 28 => "6lowpan",
        WireGuard = 29 => "wireguard",
        WifiP2p = 30 => "wifi-p2p",
        Vrf = 31 => "vrf",
        Loopback = 32 => "loopback",
        Hsr = 33 => "hsr",
        Ipvlan = 34 => "ipvlan",
        Geneve = 35 => "geneve",
    }
}

nm_u32_enum! {
    /// Device lifecycle state (`NMDeviceState`).
    pub enum NmDeviceState {
        Unknown = 0 => "unknown",
        Unmanaged = 10 => "unmanaged",
        Unavailable = 20 => "unavailable",
        Disconnected = 30 => "disconnected",
        Prepare = 40 => "prepare",
        Config = 50 => "config",
        NeedAuth = 60 => "need-auth",
        IpConfig = 70 => "ip-config",
        IpCheck = 80 => "ip-check",
        Secondaries = 90 => "secondaries",
        Activated = 100 => "activated",
        Deactivating = 110 => "deactivating",
        Failed = 120 => "failed",
    }
}

nm_u32_enum! {
    /// Reason code for a device state transition (`NMDeviceStateReason`).
    pub enum NmDeviceStateReason {
        None = 0 => "none",
        Unknown = 1 => "unknown",
        NowManaged = 2 => "now-managed",
        NowUnmanaged = 3 => "now-unmanaged",
        ConfigFailed = 4 => "config-failed",
        IpConfigUnavailable = 5 => "ip-config-unavailable",
        IpConfigExpired = 6 => "ip-config-expired",
        NoSecrets = 7 => "no-secrets",
        SupplicantDisconnect = 8 => "supplicant-disconnect",
        SupplicantConfigFailed = 9 => "supplicant-config-failed",
        SupplicantFailed = 10 => "supplicant-failed",
        SupplicantTimeout = 11 => "supplicant-timeout",
        PppStartFailed = 12 => "ppp-start-failed",
        PppDisconnect = 13 => "ppp-disconnect",
        PppFailed = 14 => "ppp-failed",
        DhcpStartFailed = 15 => "dhcp-start-failed",
        DhcpError = 16 => "dhcp-error",
        DhcpFailed = 17 => "dhcp-failed",
        SharedStartFailed = 18 => "shared-start-failed",
        SharedFailed = 19 => "shared-failed",
        AutoipStartFailed = 20 => "autoip-start-failed",
        AutoipError = 21 => "autoip-error",
        AutoipFailed = 22 => "autoip-failed",
        ModemBusy = 23 => "modem-busy",
        ModemNoDialTone = 24 => "modem-no-dial-tone",
        ModemNoCarrier = 25 => "modem-no-carrier",
        ModemDialTimeout = 26 => "modem-dial-timeout",
        ModemDialFailed = 27 => "modem-dial-failed",
        ModemInitFailed = 28 => "modem-init-failed",
        GsmApnFailed = 29 => "gsm-apn-failed",
        GsmRegistrationNotSearching = 30 => "gsm-registration-not-searching",
        GsmRegistrationDenied = 31 => "gsm-registration-denied",
        GsmRegistrationTimeout = 32 => "gsm-registration-timeout",
        GsmRegistrationFailed = 33 => "gsm-registration-failed",
        GsmPinCheckFailed = 34 => "gsm-pin-check-failed",
        FirmwareMissing = 35 => "firmware-missing",
        Removed = 36 => "removed",
        Sleeping = 37 => "sleeping",
        ConnectionRemoved = 38 => "connection-removed",
        UserRequested = 39 => "user-requested",
        Carrier = 40 => "carrier",
        ConnectionAssumed = 41 => "connection-assumed",
        SupplicantAvailable = 42 => "supplicant-available",
        ModemNotFound = 43 => "modem-not-found",
        BtFailed = 44 => "bt-failed",
        GsmSimNotInserted = 45 => "gsm-sim-not-inserted",
        GsmSimPinRequired = 46 => "gsm-sim-pin-required",
        GsmSimPukRequired = 47 => "gsm-sim-puk-required",
        GsmSimWrong = 48 => "gsm-sim-wrong",
        InfinibandMode = 49 => "infiniband-mode",
        DependencyFailed = 50 => "dependency-failed",
        Br2684Failed = 51 => "br2684-failed",
        ModemManagerUnavailable = 52 => "modem-manager-unavailable",
        SsidNotFound = 53 => "ssid-not-found",
        SecondaryConnectionFailed = 54 => "secondary-connection-failed",
        DcbFcoeFailed = 55 => "dcb-fcoe-failed",
        TeamdControlFailed = 56 => "teamd-control-failed",
        ModemFailed = 57 => "modem-failed",
        ModemAvailable = 58 => "modem-available",
        SimPinIncorrect = 59 => "sim-pin-incorrect",
        NewActivation = 60 => "new-activation",
        ParentChanged = 61 => "parent-changed",
        ParentManagedChanged = 62 => "parent-managed-changed",
        OvsdbFailed = 63 => "ovsdb-failed",
        IpAddressDuplicate = 64 => "ip-address-duplicate",
        IpMethodUnsupported = 65 => "ip-method-unsupported",
        SriovConfigurationFailed = 66 => "sriov-configuration-failed",
        PeerNotFound = 67 => "peer-not-found",
        DeviceHandlerFailed = 68 => "device-handler-failed",
        UnmanagedByDefault = 69 => "unmanaged-by-default",
        UnmanagedExternalDown = 70 => "unmanaged-external-down",
        UnmanagedLinkNotInit = 71 => "unmanaged-link-not-init",
        UnmanagedQuitting = 72 => "unmanaged-quitting",
        /// Also corresponds to deprecated `NM_DEVICE_STATE_REASON_UNMANAGED_SLEEPING` (73).
        UnmanagedManagerDisabled = 73 => "unmanaged-manager-disabled",
        UnmanagedUserConf = 74 => "unmanaged-user-conf",
        UnmanagedUserExplicit = 75 => "unmanaged-user-explicit",
        UnmanagedUserSettings = 76 => "unmanaged-user-settings",
        UnmanagedUserUdev = 77 => "unmanaged-user-udev",
        NetworkingOff = 78 => "networking-off",
        ModemNoOperatorCode = 79 => "modem-no-operator-code",
    }
}

nm_u32_enum! {
    /// Active connection lifecycle state (`NMActiveConnectionState`).
    pub enum NmActiveConnectionState {
        Unknown = 0 => "unknown",
        Activating = 1 => "activating",
        Activated = 2 => "activated",
        Deactivating = 3 => "deactivating",
        Deactivated = 4 => "deactivated",
    }
}

nm_u32_enum! {
    /// Active connection state transition reason (`NMActiveConnectionStateReason`).
    pub enum NmActiveConnectionStateReason {
        Unknown = 0 => "unknown",
        None = 1 => "none",
        UserDisconnected = 2 => "user-disconnected",
        DeviceDisconnected = 3 => "device-disconnected",
        ServiceStopped = 4 => "service-stopped",
        IpConfigInvalid = 5 => "ip-config-invalid",
        ConnectTimeout = 6 => "connect-timeout",
        ServiceStartTimeout = 7 => "service-start-timeout",
        ServiceStartFailed = 8 => "service-start-failed",
        NoSecrets = 9 => "no-secrets",
        LoginFailed = 10 => "login-failed",
        ConnectionRemoved = 11 => "connection-removed",
        DependencyFailed = 12 => "dependency-failed",
        DeviceRealizeFailed = 13 => "device-realize-failed",
        DeviceRemoved = 14 => "device-removed",
    }
}

nm_u32_enum! {
    /// Wi-Fi operating mode (`NM80211Mode`).
    pub enum Nm80211Mode {
        Unknown = 0 => "unknown",
        Adhoc = 1 => "ad-hoc",
        Infra = 2 => "infra",
        Ap = 3 => "ap",
        Mesh = 4 => "mesh",
    }
}

nm_u32_enum! {
    /// Metered status (`NMMetered`).
    pub enum NmMetered {
        Unknown = 0 => "unknown",
        Yes = 1 => "yes",
        No = 2 => "no",
        GuessYes = 3 => "guess-yes",
        GuessNo = 4 => "guess-no",
    }
}

nm_u32_enum! {
    /// Desired managed state for `Device::SetManaged` (`NMDeviceManaged`, NM 1.58+).
    pub enum NmDeviceManaged {
        No = 0 => "no",
        Yes = 1 => "yes",
        Reset = 2 => "reset",
    }
}

bitflags! {
    /// 802.11 Access Point capability flags (`NM80211ApFlags`).
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Nm80211ApFlags: u32 {
        const NONE = 0x0000_0000;
        const PRIVACY = 0x0000_0001;
        const WPS = 0x0000_0002;
        const WPS_PBC = 0x0000_0004;
        const WPS_PIN = 0x0000_0008;
    }
}

bitflags! {
    /// 802.11 Access Point security & authentication flags (`NM80211ApSecurityFlags`).
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Nm80211ApSecurityFlags: u32 {
        const NONE = 0x0000_0000;
        const PAIR_WEP40 = 0x0000_0001;
        const PAIR_WEP104 = 0x0000_0002;
        const PAIR_TKIP = 0x0000_0004;
        const PAIR_CCMP = 0x0000_0008;
        const GROUP_WEP40 = 0x0000_0010;
        const GROUP_WEP104 = 0x0000_0020;
        const GROUP_TKIP = 0x0000_0040;
        const GROUP_CCMP = 0x0000_0080;
        const KEY_MGMT_PSK = 0x0000_0100;
        const KEY_MGMT_802_1X = 0x0000_0200;
        const KEY_MGMT_SAE = 0x0000_0400;
        const KEY_MGMT_OWE = 0x0000_0800;
        const KEY_MGMT_OWE_TM = 0x0000_1000;
        const KEY_MGMT_EAP_SUITE_B_192 = 0x0000_2000;
    }
}

bitflags! {
    /// Flags for `Device::SetManaged` (`NMDeviceManagedFlags`, NM 1.58+).
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct NmDeviceManagedFlags: u32 {
        const NONE = 0x0000_0000;
        const RUNTIME = 0x0000_0001;
        const PERMANENT = 0x0000_0002;
        const PERMANENT_BY_NAME = 0x0000_0004;
        const PERMANENT_BY_MAC = 0x0000_0008;
        const SET_ADMIN_STATE = 0x0000_0010;
    }
}

bitflags! {
    /// Device interface flags (`NMDeviceInterfaceFlags`).
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct NmDeviceInterfaceFlags: u32 {
        const NONE = 0x0000_0000;
        const UP = 0x0000_0001;
        const LOWER_UP = 0x0000_0002;
        const PROMISC = 0x0000_0004;
        const CARRIER = 0x0001_0000;
        const LLDP_CLIENT_ENABLED = 0x0002_0000;
    }
}

bitflags! {
    /// Radio availability flags (`NMRadioFlags`).
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct NmRadioFlags: u32 {
        const NONE = 0x0000_0000;
        const WLAN_AVAILABLE = 0x0000_0001;
        const WWAN_AVAILABLE = 0x0000_0002;
    }
}

bitflags! {
    /// Flags for `Settings.Connection::Update2` (`NMSettingsUpdate2Flags`).
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct NmSettingsUpdate2Flags: u32 {
        const NONE = 0x0000_0000;
        const TO_DISK = 0x0000_0001;
        const IN_MEMORY = 0x0000_0002;
        const IN_MEMORY_DETACHED = 0x0000_0004;
        const IN_MEMORY_ONLY = 0x0000_0008;
        const VOLATILE = 0x0000_0010;
        const BLOCK_AUTOCONNECT = 0x0000_0020;
        const NO_REAPPLY = 0x0000_0040;
    }
}

bitflags! {
    /// Flags for `Settings::AddConnection2` (`NMSettingsAddConnection2Flags`).
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct NmSettingsAddConnection2Flags: u32 {
        const NONE = 0x0000_0000;
        const TO_DISK = 0x0000_0001;
        const IN_MEMORY = 0x0000_0002;
        const BLOCK_AUTOCONNECT = 0x0000_0020;
    }
}

bitflags! {
    /// Settings connection state flags (`NMSettingsConnectionFlags`).
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct NmSettingsConnectionFlags: u32 {
        const NONE = 0x0000_0000;
        const UNSAVED = 0x0000_0001;
        const NM_GENERATED = 0x0000_0002;
        const VOLATILE = 0x0000_0004;
        const EXTERNAL = 0x0000_0008;
    }
}

bitflags! {
    /// Active connection state flags (`NMActivationStateFlags`).
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct NmActivationStateFlags: u32 {
        const NONE = 0x0000_0000;
        const IS_CONTROLLER = 0x0000_0001;
        const IS_PORT = 0x0000_0002;
        const LAYER2_READY = 0x0000_0004;
        const IP4_READY = 0x0000_0008;
        const IP6_READY = 0x0000_0010;
        const CONTROLLER_HAS_PORTS = 0x0000_0020;
        const LIFETIME_BOUND_TO_PROFILE_VISIBILITY = 0x0000_0040;
        const EXTERNAL = 0x0000_0080;
    }
}

bitflags! {
    /// Flags for `Device::Reapply` (`NMDeviceReapplyFlags`).
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct NmDeviceReapplyFlags: u32 {
        const NONE = 0x0000_0000;
        const PRESERVE_EXTERNAL_IP = 0x0000_0001;
    }
}

bitflags! {
    /// Flags for `NetworkManager::CheckpointCreate` (`NMCheckpointCreateFlags`).
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct NmCheckpointCreateFlags: u32 {
        const NONE = 0x0000_0000;
        const DESTROY_ALL = 0x0000_0001;
        const DELETE_NEW_CONNECTIONS = 0x0000_0002;
        const DISCONNECT_NEW_DEVICES = 0x0000_0004;
        const ALLOW_OVERLAPPING = 0x0000_0008;
        const NO_PRESERVE_EXTERNAL_PORTS = 0x0000_0010;
        const TRACK_INTERNAL_GLOBAL_DNS = 0x0000_0020;
    }
}
