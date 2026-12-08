use clap::{Parser, Subcommand};
use zbus::{Connection};
extern crate anyhow;

use core::checkpoint::CpFlag;

mod core;
mod nm;

















#[derive(Debug, Parser)]
#[command(version, about, long_about = "A long about")]
struct Nccli {       // #nccli HEAD
    #[command(subcommand)]
    command: Commands,
}
#[derive(Debug, Subcommand)]
enum Commands {       // All commands section
    #[command(flatten)]
    Connection(ConnectionCommand),

    #[command(subcommand)]
    Checkpoint(CheckpointAction),

    #[command(subcommand)]
    Device(DeviceAction)

    // #[command(subcommand)]
    // Wifi(WifiCommand),

    // #[command(subcommand)]
    // Vpn(VpnCommand)
}

#[derive(Debug, Subcommand)]
enum ConnectionCommand {     // All general command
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
    Delete {
        id: String,
    },
    // Clone {
    //     id: String,
    //     name: String,
    // },
    // // Dns {
    // //   id: String,
    // //   ip: Ipv4Addr
    // // }
    // Status,
    // Watch,
    Air,
    R {
        #[arg(short, long)]
        all: bool,
        #[arg(short, long)]
        conf: bool,
        #[arg(short, long)]
        dns: bool
    },
    Check,
    Switch {
        id: String
    },

}

#[derive(Debug, Subcommand)]
enum CheckpointAction {

    #[command(visible_alias ="c")]
    Create {
        device: Option<String>,
        #[arg(short, long, default_value_t = 15)]
        time: u32,
        #[arg(short, long, value_enum)]
        flag: Vec<CpFlag>
    },
    #[command(visible_alias = "d")]
    Delete {
        path: String
    },
    #[command(visible_alias = "r")]
    Rollback {
        path: String
    },
    #[command(visible_alias ="ls")]
    List
}

#[derive(Debug, Subcommand)]
enum DeviceAction {
    #[command(visible_alias ="ls")]
    List,
    Set {
        input: String,

        #[arg(short, long)]
        auto: bool,

        #[arg(short, long, conflicts_with = "auto")]
        manual: bool
    },
    #[command(visible_alias ="ac")]
    Disconnect {
        input: String
    },
    #[command(visible_alias ="del")]
    Delete {
        input: String
    },
    Show {
        input: String
    }
    
}


// #[derive(Debug, Subcommand)]
// enum WifiCommand {      // Commands for WIFI
//     Scan,
//     Connect {
//       #[arg(short, long)]
//       pass: String,

//       id: String,
//     },
//     Password,
//     Hotspot {
//       name: String,

//       #[arg(short, long)]
//       pass: String
//     }

// }

// #[derive(Debug, Subcommand)]
// enum VpnCommand {       // Commands for VPN
//     List,
//     Import {        
//         cn_type: String,
//         path: String 
//     },
//     Export {
//         id: String,
//         path: String
//     },
//     On {
//         id: String
//     },
//     Off {
//         id: String
//     }

// }
// enum Ipv4Addr {
//     Ip
// }

#[tokio::main]
 async fn main() -> anyhow::Result<()> {
    let nccli = Nccli::parse();
    let conn = Connection::system().await?;

    match nccli.command {
        Commands::Connection(cn) => match cn {
            ConnectionCommand::List {active } => {
                core::connections::list_cn(&conn, active).await?;
            },
            ConnectionCommand::On { id } => {
                core::connections::on_cn(&conn, &id).await?;
            },
            ConnectionCommand::Off { id } => {
                core::connections::off_cn(&conn, &id).await?;
            },
            ConnectionCommand::Delete { id } => {
                core::connections::delete_cn(&conn, &id).await?;
            },
            ConnectionCommand::Air => {
                core::connections::air_cn(&conn).await?;
            },
            ConnectionCommand::R {all, conf, dns} => {
                core::connections::reload_cn(&conn, all, conf, dns).await?;
            },
            ConnectionCommand::Check => {
                core::connections::check_cn(&conn).await?;
            },
            ConnectionCommand::Switch { id } => {
                core::connections::switch_cn(&conn, &id).await?;
            },
        },
        Commands::Checkpoint(ch) => match ch {
            CheckpointAction::Create { device, time, flag } => {
                core::checkpoint::checkpoint_create(&conn, device, time, flag).await?
            },
            CheckpointAction::Delete { path } => {
                core::checkpoint::checkpoint_delete(&conn, &path).await?;
            },
            CheckpointAction::List => {
                core::checkpoint::checkpoint_list(&conn).await?
            },
            CheckpointAction::Rollback { path } => {
                core::checkpoint::checkpoint_rollback(&conn, &path).await?
            },
        },
        Commands::Device(dv) => match dv {
            DeviceAction::List => {
                core::device::device_list(&conn).await?;
            },
            DeviceAction::Set { input , auto, manual} => {
                core::device::device_set(&conn, &input, auto, manual).await?;
            },
            DeviceAction::Disconnect { input } => {
                core::device::device_disconnect(&conn, &input).await?;
            },
            DeviceAction::Delete { input } => {
                core::device::device_delete(&conn, &input).await?;
            },
            DeviceAction::Show { input } => {
                core::device::device_show(&conn, &input).await?;
            }
        }
        }


    Ok(())
}