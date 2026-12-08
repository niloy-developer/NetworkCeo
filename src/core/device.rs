use anyhow;
use zbus::Connection;
use crate::nm::{NmDeviceType, NmDeviceState};
use crate::nm::manager::NetworkManagerProxy;
use crate::nm::devices::{DeviceProxy};
use crate::nm::ip::Ip4ConfigProxy;



pub async fn device_list(conn: &Connection) -> anyhow::Result<()> {
    let nm = NetworkManagerProxy::new(conn).await?;
    let dvc_list = nm.get_all_devices().await?;
    for path in dvc_list {
        let dvc = DeviceProxy::builder(conn).path(&path).build().await?;

        let dvc_name = dvc.interface().await?;
        let auto_c = dvc.autoconnect().await?;
        
        let ip_path = dvc.ip4_config().await?;
        let gateway = if ip_path.as_str() != "/" {
            let ip = Ip4ConfigProxy::builder(conn).path(&ip_path).build().await?;
            ip.gateway().await?
        } else {
            "--".to_string()
        };
        if let Some(s) = NmDeviceType::from_u32(dvc.device_type().await?) {
        println!("Name: {dvc_name} Auto: {auto_c} Type {s} || IP {gateway} ");
        }

    }
    Ok(())
}

pub async fn device_show (conn: &Connection, input: &str) -> anyhow::Result<()> {

    let nm = NetworkManagerProxy::new(conn).await?;
    let device_path = nm.get_all_devices().await?;

    for path in device_path {
        let device = DeviceProxy::builder(conn)
            .path(&path)
            .build()
            .await?;

        if input == device.interface().await? {
            let driver = device.driver().await?;
            let fm_verson = device.firmware_version().await?;
            let hw_address = device.hw_address().await?;
             if let Some(state) = NmDeviceState::from_u32(device.state().await?) {
                println!("Error Device {input} state not found");
             };
            // let state_reason = NmDeviceStateReason::from_u32((device.state_reason()).await?);
            let real = device.real().await?;
            let available_connections = device.available_connections().await?;

            // if device.device_type().await? == NmDeviceType::Ethernet as u32 {
            //     let eth = DeviceWired::builder(conn)
            //         .path()
            // }
            
            println!("Driver: {driver} | Firmware Version: {fm_verson} | hw address: {hw_address} | State: ___ | Real Connection: {real}");
            break;
        }
    }
    Ok(())
}

pub async fn device_set (conn: &Connection, input: &str, autoconnect: bool, manual: bool) -> anyhow::Result<()> {

    let nm = NetworkManagerProxy::new(conn).await?;
    let device_path = nm.get_all_devices().await?;

    for path in device_path {
        let device = DeviceProxy::builder(conn)
            .path(&path)
            .build()
            .await?;

        if input == device.interface().await? {
            if autoconnect {
                device.set_autoconnect(autoconnect).await?;
                break;
            }else if manual {
                device.set_managed(manual).await?;
                break;
            }
        }
    }
    Ok(())
}

pub async fn device_disconnect(conn: &Connection, input: &str) -> anyhow::Result<()> {

    let nm =NetworkManagerProxy::new(conn).await?;
    let device_path = nm.get_all_devices().await?;

    for path in device_path {
        let device = DeviceProxy::builder(conn)
            .path(&path)
            .build()
            .await?;

        if input == device.interface().await?{
            device.disconnect().await?;
            break;
        }
    }

    Ok(())
}

pub async fn device_delete(conn: &Connection, input: &str) -> anyhow::Result<()> {
    
    let nm = NetworkManagerProxy::new(conn).await?;
    let device_path = nm.get_all_devices().await?;

    for path in device_path {
        let device = DeviceProxy::builder(conn)
            .path(&path)
            .build()
            .await?;
        
        if input == device.interface().await? {
            device.delete().await?;
            break;
        }
    }
    Ok(())
}