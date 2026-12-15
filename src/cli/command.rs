use clap::{Parser, Subcommand, Args};
use crate::core::checkpoint::CpFlag;

#[derive(Debug, Parser)]
#[command(
    name="nccli",
    version,
    about="Network CEO — A modern, D-Bus-native alternative to nmcli",
    long_about="Manage Linux connections, devices, Wi-Fi, DNS presets, and auto-rollback checkpoints directly over NetworkManager D-Bus"
)]
pub struct Nccli {
    // #nccli HEAD
    #[command(subcommand)]
    pub command: Commands,
}
#[derive(Debug, Subcommand)]
pub enum Commands {
    #[command(flatten)]
    Connection(ConnectionAction),

    /// Manage auto-rollback NetworkManager checkpoints
    #[command(subcommand, visible_alias = "cp")]
    Checkpoint(CheckpointAction),

    /// Inspect and control network interfaces
    #[command(subcommand, visible_alias = "dev")]
    Device(DeviceAction),

    /// Configure per-connection or global DNS and presets
    #[command(subcommand)]
    Dns(DnsAction),

    /// Scan, connect, forget, and share Wi-Fi hotspots
    #[command(subcommand, visible_alias = "wf")]
    Wifi(WifiAction),
}

#[derive(Debug, Subcommand)]
pub enum ConnectionAction {
    /// List saved (or only active) connection profiles
    #[command(visible_alias = "ls")]
    List {
        /// show only active connections
        #[arg(short, long)]
        active: bool,
    },
    /// show detailed info of a profile
    Show {
        /// Connection name or uuid
        id: String
    },
    /// Activate a connection profile
    #[command(visible_alias = "up")]
    On {
        /// Connection name or uuid
        id: String,
    },
    /// Deactivate an active connection
    #[command(visible_alias = "down")]
    Off {
        /// Connection name or uuid
        id: String,
    },
    /// Switch betwwen connection 
    #[command(visible_alias = "sw")]
    Switch {
        /// Connection name or uuid
        id: String,
        /// Extra connection name or uuuid to keep it up (repeatable)
        #[arg(short, long)]
        keep: Vec<String>
    },
    /// Create a new connection profile
    #[command(visible_alias = "c")]
    Create {
        /// Connection name
        name: String,
        /// Connection type (ethernet, wifi, dummy, etc.)
        #[arg(default_value = "ethernet")]
        conn_type: String,
        /// Bind to a specific interface name
        #[arg(short = 'i', long)]
        iface: Option<String>,
        /// Static IPv4 in CIDR format (e.g. 192.168.1.50/24)
        #[arg(long = "ip")]
        ip_cidr: Option<String>,
        /// Static IPv4 gateway (e.g. 192.168.1.1)
        #[arg(long = "gw")]
        gateway: Option<String>,
    },
    /// Duplicate an existing profile under a new name
    #[command(visible_alias = "cc")]
    Clone {
        /// Connection name or uuid
        id: String,
        /// Name for the cloned profile
        name: String

    },
    /// Modify settings on an existing connection profile
    #[command(visible_alias = "mod")]
    Modify {
        /// Connection name or uuid
        id: String,
        #[command(flatten)]
        args: ModifyArgs

    },
    /// Permanently delete a Connection
    #[command(visible_alias = "del")]
    Delete {
        /// Connection name or uuid
        id: String,
    },
    /// Toggle global networking on/off (airplane mode)
    #[command(visible_alias = "airplane")]
    Air,
    /// Reload NetworkManager daemon config, DNS, or saved profiles
    Reload {
        #[arg(short, long)]
        all: bool,
        #[arg(short, long)]
        conf: bool,
        #[arg(short, long)]
        dns: bool,
        #[arg(short, long)]
        profiles: bool
    },
    /// Check current internet connectivity state
    Check,
}

#[derive(Debug, Args)]
pub struct ModifyArgs {
    /// Rename the connection
    #[arg(long = "name")]
    pub new_name: Option<String>,
    /// Enable or disable autoconnect
    #[arg(long)]
    pub autoconnect: Option<bool>,
    /// Autoconnect priority (higher connects first)
    #[arg(long, allow_hyphen_values = true)]
    pub priority: Option<i32>,
    /// Bind to an interface (or pass "none" to unbind)
    #[arg(long)]
    pub iface: Option<String>,
    /// Set interface MTU size
    #[arg(long)]
    pub mtu: Option<u32>,
    /// Reset IPv4 back to DHCP
    #[arg(long, conflicts_with_all = ["static_ip", "gateway"])]
    pub dhcp: bool,
    /// Set static IPv4 in CIDR format (e.g. 192.168.1.50/24)
    #[arg(long = "ip")]
    pub static_ip: Option<String>,
    /// Set IPv4 gateway
    #[arg(long = "gw")]
    pub gateway: Option<String>,
}

#[derive(Debug, Subcommand)]
pub enum CheckpointAction {
    /// Create a safety checkpoint with auto-rollback timer
    #[command(visible_alias = "c")]
    Create {
        /// Interface to snapshot (omit to snapshot all devices)
        device: Option<String>,
        /// Auto-rollback timeout in seconds
        #[arg(short, long, default_value_t = 15)]
        time: u32,
        /// Optional checkpoint behavior flags
        #[arg(short, long, value_enum)]
        flag: Vec<CpFlag>,
    },
    /// List active checkpoints
    #[command(visible_alias = "ls")]
    List,
    /// Roll back immediately to a checkpoint ID
    #[command(visible_alias = "rb")]
    Rollback {
        /// Checkpoint ID (e.g. 1) or D-Bus path
        path: String,
    },
    /// Destroy a checkpoint and keep current changes
    #[command(visible_alias = "del")]
    Delete {
        /// Checkpoint ID, D-Bus path, or "all"
        path: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum DeviceAction {
    /// List network devices
    #[command(visible_alias = "ls")]
    List {
        /// Include unrealized virtual devices
        #[arg(short, long)]
        all: bool,
    },
    /// Show hardware, IP, link speed, and compatible profiles
    Show {
        /// Interface name (e.g. wlan0, eth0)
        iface: String,
    },
    /// Change device autoconnect or managed state
    Set {
        /// Interface name
        iface: String,
        /// Enable/disable autoconnect
        #[arg(short = 'a', long)]
        autoconnect: Option<bool>,
        /// Enable/disable NetworkManager management
        #[arg(short = 'm', long)]
        managed: Option<bool>,
    },
    /// Auto-connect a device using its best saved profile
    #[command(visible_alias = "con")]
    Connect { iface: String },
    /// Disconnect a device
    #[command(visible_alias = "dis")]
    Disconnect { iface: String },
    /// Delete a virtual/software interface
    #[command(visible_alias = "del")]
    Delete { iface: String },
    /// Show upstream switch/port info via LLDP
    Lldp { iface: String },
    /// Live RX/TX bandwidth speedometer
    Speed {
        /// Interface name
        iface: String,
        /// Refresh interval in milliseconds
        #[arg(short, long, default_value_t = 1000)]
        ms: u32,
    },
}

#[derive(Debug, Subcommand)]
pub enum DnsAction {
    /// Show active DNS mode, manager, and nameservers
    #[command(visible_alias = "st")]
    Status,
    /// Set DNS servers or preset (cloudflare, google, quad9, adguard)
    Set {
        /// Connection UUID
        uuid: String,
        /// Preset name or comma-separated IPv4 list
        server: String,
    },
    /// Reset connection DNS back to automatic DHCP
    Reset {
        /// Connection UUID
        uuid: String,
    },
    /// View, set, or clear ("clear") system-wide global DNS
    #[command(visible_alias = "g")]
    Global {
        /// Preset, IP list, or "clear" (omit to view current)
        server: Option<String>,
    },
    /// Reload DNS configuration and flush cache
    Flush {
        /// Perform full DNS reload instead of resolv.conf only
        #[arg(short, long)]
        full: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum WifiAction {
    /// Scan nearby Wi-Fi access points
    #[command(visible_alias = "ls")]
    Scan,
    /// Connect to a Wi-Fi network (prompts securely if password omitted)
    #[command(visible_alias = "con")]
    Connect {
        /// Network SSID
        ssid: String,
        /// Optional password (omit for hidden prompt or open Wi-Fi)
        #[arg(short, long)]
        password: Option<String>,
    },
    /// Disconnect active Wi-Fi interface
    #[command(visible_alias = "dis")]
    Disconnect,
    /// Delete a saved Wi-Fi profile
    #[command(visible_alias = "rm")]
    Forget {
        /// Network SSID to forget
        ssid: String,
    },
    /// Start a local Wi-Fi hotspot
    #[command(visible_alias = "hot")]
    Hotspot {
        /// Hotspot SSID
        ssid: String,
        /// Hotspot password (min 8 chars)
        password: String,
        /// Radio band ("bg" for 2.4GHz, "a" for 5GHz)
        #[arg(short, long, default_value = "bg")]
        band: String,
    },
    /// Edit saved hotspot SSID or password
    #[command(visible_alias = "he")]
    HotspotEdit {
        #[arg(short, long)]
        ssid: Option<String>,
        #[arg(short, long)]
        password: Option<String>,
    },
    /// Reveal saved hotspot password
    #[command(visible_alias = "hs")]
    HotspotShow,
}