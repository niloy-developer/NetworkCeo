use clap::{Parser, Subcommand, Args};
use crate::core::checkpoint::CpFlag;

#[derive(Debug, Parser)]
#[command(version, about, long_about = "A long about")]
pub struct Nccli {
    // #nccli HEAD
    #[command(subcommand)]
    pub command: Commands,
}
#[derive(Debug, Subcommand)]
pub enum Commands {
    // All commands section
    #[command(flatten)]
    Connection(ConnectionAction),

    #[command(subcommand)]
    Checkpoint(CheckpointAction),

    #[command(subcommand)]
    Device(DeviceAction),

    #[command(subcommand)]
    Dns(DnsAction),

    #[command(subcommand)]
    Wifi(WifiAction),
    // #[command(subcommand)]
    // Vpn(VpnCommand)
}

#[derive(Debug, Subcommand)]
pub enum ConnectionAction {
    #[command(visible_alias = "ls")]
    List {
        #[arg(short, long)]
        active: bool,
        // #[arg(short, long)]
        // fields: Option<String>,
    },
    On {
        id: String,
    },
    Off {
        id: String,
    },
    #[command(visible_alias = "del")]
    Delete {
        id: String,
    },
    Air,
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
    Check,
    #[command(visible_alias = "sw")]
    Switch {
        id: String,
        #[arg(short, long)]
        keep: String
    },
    Show {
        id: String
    },
    #[command(visible_alias = "cc")]
    Clone {
        id: String,
        #[arg(short, long)]
        name: String

    },
    #[command(visible_alias = "c")]
    Create {
        #[arg(short, long)]
        name: String,
        #[arg(short, long)]
        conn_type: String,
        #[arg(short, long)]
        iface: Option<String>,
        #[arg(short, long)]
        ip_cidr: Option<String>,
        #[arg(short, long)]
        gateway: Option<String>,
    },
    #[command(visible_alias = "mod")]
    Modify {
        id: String,
        #[command(flatten)]
        args: ModifyArgs

    }
}

#[derive(Debug, Args)]
pub struct ModifyArgs {
    #[arg(long = "name")]
    pub new_name: Option<String>,
    #[arg(long)]
    pub autoconnect: Option<bool>,
    #[arg(long, allow_hyphen_values = true)]
    pub priority: Option<i32>,
    #[arg(long)]
    pub iface: Option<String>,
    #[arg(long)]
    pub mtu: Option<u32>,
    #[arg(long, conflicts_with_all = ["static_ip", "gateway"])]
    pub dhcp: bool,
    #[arg(long = "ip")]
    pub static_ip: Option<String>,
    #[arg(long = "gw")]
    pub gateway: Option<String>,

}

#[derive(Debug, Subcommand)]
pub enum CheckpointAction {
    #[command(visible_alias = "c")]
    Create {
        device: Option<String>,
        #[arg(short, long, default_value_t = 15)]
        time: u32,
        #[arg(short, long, value_enum)]
        flag: Vec<CpFlag>,
    },
    #[command(visible_alias = "d")]
    Delete { path: String },
    #[command(visible_alias = "r")]
    Rollback { path: String },
    #[command(visible_alias = "ls")]
    List,
}

#[derive(Debug, Subcommand)]
pub enum DeviceAction {
    #[command(visible_alias = "ls")]
    List {
        #[arg(short, long)]
        all: bool
    },
    Set {
        input: String,

        #[arg(short, long)]
        auto: Option<bool>,

        #[arg(short, long, conflicts_with = "auto")]
        manual: Option<bool>,
    },
    #[command(visible_alias = "con")]
    Connect {
        iface: String
    },
    #[command(visible_alias = "dis")]
    Disconnect {
        input: String,
    },
    #[command(visible_alias = "del")]
    Delete {
        input: String,
    },
    Show {
        input: String,
    },
    Lldp{
        iface: String
    },
    Speed {
        iface: String,
        #[arg(short, long)]
        ms: u32
    }
}

#[derive(Debug, Subcommand)]
pub enum DnsAction {
    Status,
    Set {
        #[arg(short, long)]
        uuid: String,
        #[arg(short, long)]
        server: String
    },
    Reset {
        #[arg(short, long)]
        uuid: String
    },
    #[command(visible_alias = "dg")]
    Dnsg {
        #[arg(short, long)]
        server: Option<String>
    },
    Flush {
        #[arg(short, long)]
        full: bool
    }
}

#[derive(Debug, Subcommand)]
pub enum WifiAction {
    // Commands for WIFI
    Scan,
    #[command(visible_alias = "con")]
    Connect {
        #[arg(short, long)]
        ssid: String,
        #[arg(short, long)]
        password: Option<String>,
    },
    #[command(visible_alias = "dis")]
    Disconnect,
    #[command(visible_alias = "frg")]
    Forget {
        #[arg(short, long)]
        ssid: String,
    },
    #[command(visible_alias = "hot")]
    Hotspot {
        #[arg(short, long)]
        ssid: String,
        #[arg(short, long)]
        password: String,
        #[arg(short, long)]
        band: String
    },
    #[command(visible_alias = "hote")]
    HotspotEdit {
        #[arg(short, long)]
        ssid: Option<String>,
        #[arg(short, long)]
        password: Option<String>,
    },
    #[command(visible_alias = "hs")]
    Hshow
}