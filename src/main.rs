use clap::{Parser, Subcommand, Args};
use zbus::Connection;
extern crate anyhow;
use core::checkpoint::CpFlag;

use crate::core::connections::ModifyOptions;
mod core;
mod nm;

#[derive(Debug, Parser)]
#[command(version, about, long_about = "A long about")]
struct Nccli {
    // #nccli HEAD
    #[command(subcommand)]
    command: Commands,
}
#[derive(Debug, Subcommand)]
enum Commands {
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
enum ConnectionAction {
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
struct ModifyArgs {
    #[arg(long = "name")]
    new_name: Option<String>,
    #[arg(long)]
    autoconnect: Option<bool>,
    #[arg(long, allow_hyphen_values = true)]
    priority: Option<i32>,
    #[arg(long)]
    iface: Option<String>,
    #[arg(long)]
    mtu: Option<u32>,
    #[arg(long, conflicts_with_all = ["static_ip", "gateway"])]
    dhcp: bool,
    #[arg(long = "ip")]
    static_ip: Option<String>,
    #[arg(long = "gw")]
    gateway: Option<String>,

}

#[derive(Debug, Subcommand)]
enum CheckpointAction {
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
enum DeviceAction {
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
        ms: u32
    }
}

#[derive(Debug, Subcommand)]
enum DnsAction {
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
enum WifiAction {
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

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let nccli = Nccli::parse();
    let conn = Connection::system().await?;

    match nccli.command {
        Commands::Connection(cn) => match cn {
            ConnectionAction::List { active } => {
                core::connections::list_cn(&conn, active).await?;
            },
            ConnectionAction::On { id } => {
                core::connections::on_cn(&conn, &id).await?;
            },
            ConnectionAction::Off { id } => {
                core::connections::off_cn(&conn, &id).await?;
            },
            ConnectionAction::Delete { id } => {
                core::connections::delete_cn(&conn, &id).await?;
            },
            ConnectionAction::Air => {
                core::connections::air_cn(&conn).await?;
            },
            ConnectionAction::Reload { all, conf, dns , profiles} => {
                core::connections::reload_cn(&conn, all, conf, dns, profiles).await?;
            },
            ConnectionAction::Check => {
                core::connections::check_cn(&conn).await?;
            },
            ConnectionAction::Switch { id, keep } => {
                core::connections::switch_cn(&conn, &id, &[keep]).await?;
            },
            ConnectionAction::Show { id } => {
                core::connections::show_cn(&conn, &id).await?;
            },
            ConnectionAction::Clone { id, name } => {
                core::connections::clone_cn(&conn, &id, &name).await?;
            },
            ConnectionAction::Create { name, conn_type, iface, ip_cidr, gateway } =>{
                core::connections::create_cn(&conn, &name, &conn_type, iface.as_deref(), ip_cidr.as_deref(), gateway.as_deref()).await?;
            },
            ConnectionAction::Modify { id, args } => {
                let opts = ModifyOptions {
                        new_name: args.new_name.as_deref(),
                        autoconnect: args.autoconnect,
                        priority: args.priority,
                        iface: args.iface.as_deref(),
                        mtu: args.mtu,
                        dhcp: args.dhcp,
                        static_ip: args.static_ip.as_deref(),
                        gateway: args.gateway.as_deref(),
                };
                core::connections::modify_cn(&conn, &id, opts).await?;
            }
        },
        Commands::Checkpoint(ch) => match ch {
            CheckpointAction::Create { device, time, flag } => {
                core::checkpoint::checkpoint_create(&conn, device, time, flag).await?
            }
            CheckpointAction::Delete { path } => {
                core::checkpoint::checkpoint_delete(&conn, &path).await?;
            }
            CheckpointAction::List => core::checkpoint::checkpoint_list(&conn).await?,
            CheckpointAction::Rollback { path } => {
                core::checkpoint::checkpoint_rollback(&conn, &path).await?
            }
        },
        Commands::Device(dv) => match dv {
            DeviceAction::List {all} => {
                core::device::device_list(&conn, all).await?;
            }
            DeviceAction::Set {
                input,
                auto,
                manual,
            } => {
                core::device::device_set(&conn, &input, auto, manual).await?;
            }
            DeviceAction::Disconnect { input } => {
                core::device::device_disconnect(&conn, &input).await?;
            }
            DeviceAction::Connect { iface } => {
                core::device::device_connect(&conn, &iface).await?;
            }
            DeviceAction::Delete { input } => {
                core::device::device_delete(&conn, &input).await?;
            }
            DeviceAction::Show { input } => {
                core::device::device_show(&conn, &input).await?;
            }
            DeviceAction::Lldp { iface } => {
                core::device::device_lldp(&conn, &iface).await?;
            }
            DeviceAction::Speed { iface, ms } => {
                core::device::device_speed(&conn, &iface, ms).await?;
            }
        },
        Commands::Dns(dns) => match dns {
            DnsAction::Status => {
                core::dns::dns_status(&conn).await?;
            },
            DnsAction::Set { uuid, server } => {
                core::dns::dns_set(&conn, &uuid, &server).await?;
            },
            DnsAction::Reset { uuid } => {
                core::dns::dns_reset(&conn, &uuid).await?;
            },
            DnsAction::Dnsg { server } => {
                core::dns::dns_global(&conn, server.as_deref()).await?;
            },
            DnsAction::Flush { full } => {
                core::dns::dns_flush(&conn, full).await?;
            }
        },
        Commands::Wifi(wf) => match wf {
            WifiAction::Scan => {
                core::wifi::wifi_scan(&conn).await?;
            },
            WifiAction::Connect { ssid, password } => {
                let pass: Option<String> = match password {
                    Some(p) => Some(p),
                    None => {
                        let typed = rpassword::prompt_password("Password (press Enter for Open Wi-Fi): ")?;
                        if typed.is_empty() {None} else {Some(typed)}
                    }
                };
                core::wifi::wifi_connect(&conn, &ssid, pass.as_deref()).await?;
            },
            WifiAction::Disconnect => {
                core::wifi::wifi_disconnect(&conn).await?;
            },
            WifiAction::Forget { ssid } => {
                core::wifi::wifi_forget(&conn, &ssid).await?;
            },
            WifiAction::Hotspot { ssid, password, band } => {
                core::wifi::wifi_hotspot(&conn, &ssid, &password, &band).await?;
            },
            WifiAction::HotspotEdit { ssid, password } => {
                core::wifi::wifi_hotspot_edit(&conn, ssid.as_deref(), password.as_deref()).await?;
            },
            WifiAction::Hshow => {
                core::wifi::wifi_hotspot_pass_show(&conn).await?;
            }
        },
    }

    Ok(())
}
