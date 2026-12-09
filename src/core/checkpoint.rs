

use anyhow;
use crate::nm::NmCheckpointCreateFlags;
use clap::ValueEnum;
use zbus::{Connection, OwnedObjectPath};
use crate::nm::manager::{NetworkManagerProxy, CheckpointProxy};
use crate::nm::devices::DeviceProxy;

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum CpFlag {
    DestroyAll,
    DeleteNew,
    DisconnectNew,
    AllowOverLaping,
    NoPreservePorts,
    TrackDns
}

// Helper fn
fn build_checkpoint_flag (cli_flags: &[CpFlag]) -> u32 {
    let mut combine = NmCheckpointCreateFlags::NONE;

    for flag in cli_flags {
        combine |= match flag {
            CpFlag::DestroyAll => NmCheckpointCreateFlags::DESTROY_ALL,
            CpFlag::DeleteNew => NmCheckpointCreateFlags::DELETE_NEW_CONNECTIONS,
            CpFlag::DisconnectNew => NmCheckpointCreateFlags::DISCONNECT_NEW_DEVICES,
            CpFlag::AllowOverLaping => NmCheckpointCreateFlags::ALLOW_OVERLAPPING,
            CpFlag::NoPreservePorts => NmCheckpointCreateFlags::NO_PRESERVE_EXTERNAL_PORTS,
            CpFlag::TrackDns => NmCheckpointCreateFlags::TRACK_INTERNAL_GLOBAL_DNS
        };

    }
    combine.bits()
}

fn short_cp_id (path: &OwnedObjectPath) -> &str {
    path.as_str().rsplit("/").next().unwrap_or(path.as_str())
}

fn parse_checkpoint_path (input: &str) -> anyhow::Result<OwnedObjectPath> {
    let raw = if input == "all" || input == "/" {
        "/".to_string()
    } else if input.starts_with("/"){
        input.to_string()
    } else {
        format!("/org/freedesktop/NetworkManager/Checkpoint/{input}")
    };

    Ok(OwnedObjectPath::try_from(raw)?)
}



//main fn start
pub async fn checkpoint_create (conn: &Connection, device: Option<String>, time: u32, flags: Vec<CpFlag>) -> anyhow::Result<()>{

    if let Some(device) = device {
        let nm = NetworkManagerProxy::new(conn).await?;
        let device_path = nm.get_device_by_ip_iface(&device).await?;
        let data = nm.checkpoint_create(&[&device_path], time, build_checkpoint_flag(&flags)).await?;

        dbg!(data);
    } else {
        println!("Error: Please enter a Device name");
    }

    Ok(())
}

pub async fn checkpoint_delete (conn: &Connection, path: &str) -> anyhow::Result<()> {

    let nm = NetworkManagerProxy::new(conn).await?;
    let chc_path = parse_checkpoint_path(path)?;
    nm.checkpoint_destroy(&chc_path).await?;

    if path == "all" || path == "/" {
        println!("Distroyed all active checkpoints and changes kept");
    } else {
        println!("Distroyed checkpoint #{} changes kept", short_cp_id(&chc_path));
    }
    Ok(())
}

pub async fn checkpoint_list (conn: &Connection) -> anyhow::Result<()> {

    let nm = NetworkManagerProxy::new(conn).await?;
    let chc_path = nm.checkpoints().await?;

    if chc_path.is_empty() {
        println!("No Active Checkpoint");
        return Ok(())
    }

    for path in chc_path {
        let chc = CheckpointProxy::builder(conn)
            .path(&path)
            .build()
            .await?;
        
        let id = short_cp_id(&path);
        let timeout = chc.rollback_timeout().await?;
        let mut ifaces = Vec::new();

        for dev_path in chc.devices().await? {
            if let Ok(dev) = DeviceProxy::builder(conn).path(&dev_path).build().await
                && let Ok(name) = dev.interface().await
            {
                ifaces.push(name);
            }
        }

        println!("Id: #{id} | Timeout: {timeout}s | device: {}", ifaces.join(", "));
    }
    Ok(())
}

pub async fn checkpoint_rollback (conn: &Connection, path: &str) -> anyhow::Result<()> {

    if path == "all" || path == "/" {
        anyhow::bail!("Specify a checkpoint id to roll back (run 'nccli checkpoint list' to see IDs");
    }
    let nm = NetworkManagerProxy::new(conn).await?;
    let chc_path = parse_checkpoint_path(path)?;

    let results = nm.checkpoint_rollback(&chc_path).await?;
    println!("Rolled back checkpoint #{} ({} device(s) restored)", short_cp_id(&chc_path), results.len());
    Ok(())
}