use zbus::Connection;

use crate::core;
use crate::core::connections::ModifyOptions;
use crate::cli::command::{
    CheckpointAction, Commands, ConnectionAction, DeviceAction, DnsAction, Nccli, WifiAction,
};


pub async fn parser(nccli: Nccli, conn: Connection) -> anyhow::Result<()> {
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
                core::connections::switch_cn(&conn, &id, &keep).await?;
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
                iface,
                autoconnect,
                managed,
            } => {
                core::device::device_set(&conn, &iface, autoconnect, managed).await?;
            }
            DeviceAction::Disconnect { iface } => {
                core::device::device_disconnect(&conn, &iface).await?;
            }
            DeviceAction::Connect { iface } => {
                core::device::device_connect(&conn, &iface).await?;
            }
            DeviceAction::Delete { iface } => {
                core::device::device_delete(&conn, &iface).await?;
            }
            DeviceAction::Show { iface } => {
                core::device::device_show(&conn, &iface).await?;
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
            DnsAction::Global { server } => {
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
            WifiAction::HotspotShow => {
                core::wifi::wifi_hotspot_pass_show(&conn).await?;
            }
        },
    }

    Ok(())
}