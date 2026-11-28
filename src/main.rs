use clap::{Parser, Subcommand};

mod commands;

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
    Wifi(WifiCommand),

    #[command(subcommand)]
    Vpn(VpnCommand)
}

#[derive(Debug, Subcommand)]
enum ConnectionCommand {     // All general command
    List {
        #[arg(short, long)]
        active: bool,
        #[arg(short, long)]
        fields: Option<String>,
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
    Clone {
        id: String,
        name: String,
    },
    Dns {
      id: String,
      ip: String
    },
    Cn {
        id: String,
        name: String
    },
    Status,
    Devices,
    Watch,
    Air

}

#[derive(Debug, Subcommand)]
enum WifiCommand {      // Commands for WIFI
    Scan,
    Connect {
      #[arg(short, long)]
      pass: String,

      id: String,
    },
    Password,
    Hotspot {
      name: String,

      #[arg(short, long)]
      pass: String
    }

}

#[derive(Debug, Subcommand)]
enum VpnCommand {       // Commands for VPN
    List,
    Import {        
        cn_type: String,
        path: String 
    },
    Export {
        id: String,
        path: String
    },
    On {
        id: String
    },
    Off {
        id: String
    }

}
// enum Ipv4Addr {
//     Ip
// }

fn main() {
    let nccli = Nccli::parse();

    match nccli.command {
        Commands::Connection(cn) => match cn {
            ConnectionCommand::List { active, fields } => {
                commands::connections::list(active, fields);
            },
            ConnectionCommand::On { id } => {
                commands::connections::of_connection(&id, true);
            },
            ConnectionCommand::Off { id } => {
                commands::connections::of_connection(&id, false);
            },
            ConnectionCommand::Delete { id } => {
                commands::connections::delete_cn(&id);
            },
            ConnectionCommand::Clone { id, name } => {
                commands::connections::clone_cn(id, name);
            },
            ConnectionCommand::Status => {
                commands::connections::status_cn();
            },
            ConnectionCommand::Devices => {
                commands::connections::device_cn();
            },
            ConnectionCommand::Watch => {
                commands::connections::watch_cn();
            },
            ConnectionCommand::Air => {
                commands::connections::air_cn();
            },
            ConnectionCommand::Dns { id, ip } => {
                commands::connections::dns_cn(&id, &ip);
            },
            ConnectionCommand::Cn { id, name } => {
                commands::connections::changename_cn(&id, &name);
            }

        },

// WIFI Commands section

        Commands::Wifi(wc) => match wc {
            WifiCommand::Scan => {
              commands::wifi::scan_wf();
            },
            WifiCommand::Connect { id, pass } => {
              commands::wifi::connect_wf(id, pass);
            },
            WifiCommand::Password => {
              commands::wifi::show_password_wf();
            }
            WifiCommand::Hotspot { name, pass } => {
              commands::wifi::hotspot_wf(name, pass);
            }
        }

// VPN Command section

        Commands::Vpn(vc) => match vc {
            VpnCommand::List => {
                commands::vpn::list_vc();
            }
            VpnCommand::Import { cn_type, path } => {
                commands::vpn::import_vc(cn_type, path);
            }
            VpnCommand::Export { id, path } => {
                commands::vpn::export_vc(id, path);
            }
            VpnCommand::On { id } => {
                commands::vpn::on_vpn(id);
            }
            VpnCommand::Off { id } => {
                commands::vpn::off_vpn(id);
            }
        }
    }
}
