use crate::nm::NmCheckpointCreateFlags;
use crate::nm::devices::DeviceProxy;
use crate::nm::manager::{CheckpointProxy, NetworkManagerProxy};
use crate::ui;
use anyhow;
use clap::ValueEnum;
use comfy_table::Cell;
use zbus::{Connection, OwnedObjectPath};
use comfy_table::{Attribute, Color};


#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum CpFlag {
    DestroyAll,
    DeleteNew,
    DisconnectNew,
    AllowOverLaping,
    NoPreservePorts,
    TrackDns,
}

// Helper fn
fn build_checkpoint_flag(cli_flags: &[CpFlag]) -> u32 {
    let mut combine = NmCheckpointCreateFlags::NONE;

    for flag in cli_flags {
        combine |= match flag {
            CpFlag::DestroyAll => NmCheckpointCreateFlags::DESTROY_ALL,
            CpFlag::DeleteNew => NmCheckpointCreateFlags::DELETE_NEW_CONNECTIONS,
            CpFlag::DisconnectNew => NmCheckpointCreateFlags::DISCONNECT_NEW_DEVICES,
            CpFlag::AllowOverLaping => NmCheckpointCreateFlags::ALLOW_OVERLAPPING,
            CpFlag::NoPreservePorts => NmCheckpointCreateFlags::NO_PRESERVE_EXTERNAL_PORTS,
            CpFlag::TrackDns => NmCheckpointCreateFlags::TRACK_INTERNAL_GLOBAL_DNS,
        };
    }
    combine.bits()
}

fn short_cp_id(path: &OwnedObjectPath) -> &str {
    path.as_str().rsplit("/").next().unwrap_or(path.as_str())
}

fn parse_checkpoint_path(input: &str) -> anyhow::Result<OwnedObjectPath> {
    let raw = if input == "all" || input == "/" {
        "/".to_string()
    } else if input.starts_with("/") {
        input.to_string()
    } else {
        format!("/org/freedesktop/NetworkManager/Checkpoint/{input}")
    };

    Ok(OwnedObjectPath::try_from(raw)?)
}

//main fn start
pub async fn checkpoint_create(
    conn: &Connection,
    device: Option<String>,
    time: u32,
    flags: Vec<CpFlag>,
) -> anyhow::Result<()> {
        let nm = NetworkManagerProxy::new(conn).await?;
        let flag_bits = build_checkpoint_flag(&flags);

        let (cp_path, scope) = if let Some(dev) = device {
        let dev_path = nm.get_device_by_ip_iface(&dev).await?;
        let cp = nm.checkpoint_create(&[&dev_path], time, flag_bits).await?;
        (cp, dev)
    } else {
        let cp = nm.checkpoint_create(&[], time, flag_bits).await?;
        (cp, "all devices".to_string())
    };
    
    ui::ok(&format!(
        "Created checkpoint #{} for {scope} (auto-rollback in {time}s)",
        short_cp_id(&cp_path)
    ));

    Ok(())
}

pub async fn checkpoint_delete(conn: &Connection, path: &str) -> anyhow::Result<()> {
    let nm = NetworkManagerProxy::new(conn).await?;
    let chc_path = parse_checkpoint_path(path)?;
    nm.checkpoint_destroy(&chc_path).await?;

    if path == "all" || path == "/" {
        ui::ok("Distroyed all active checkpoints and changes kept");
    } else {
        ui::ok(&format!(
            "Distroyed checkpoint #{} changes kept",
            short_cp_id(&chc_path)
        ));
    }
    Ok(())
}

pub async fn checkpoint_list(conn: &Connection) -> anyhow::Result<()> {
    let nm = NetworkManagerProxy::new(conn).await?;
    let chc_path = nm.checkpoints().await?;

    if chc_path.is_empty() {
        ui::err("No Active Checkpoint");
        return Ok(());
    }

    ui::print_header("Checkpoints", &format!("({} active)", chc_path.len()));
    let mut table = ui::new_table(&["ID", "TIMEOUT", "DEVICES"]);

    for path in chc_path {
        let chc = CheckpointProxy::builder(conn).path(&path).build().await?;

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

        let dev_cell = if ifaces.is_empty() {
            Cell::new("all").add_attribute(Attribute::Dim)
        } else {
            Cell::new(ifaces.join(", ")).fg(Color::Blue)
        };

        table.add_row(vec![
            Cell::new(format!("#{id}")).add_attribute(Attribute::Bold),
            Cell::new(format!("{timeout}s")).fg(Color::Yellow),
            dev_cell
        ]);
    }
    println!("{table}");
    Ok(())
}

pub async fn checkpoint_rollback(conn: &Connection, path: &str) -> anyhow::Result<()> {
    if path == "all" || path == "/" {
        anyhow::bail!(
            "Specify a checkpoint id to roll back (run 'nccli checkpoint list' to see IDs"
        );
    }
    let nm = NetworkManagerProxy::new(conn).await?;
    let chc_path = parse_checkpoint_path(path)?;

    let results = nm.checkpoint_rollback(&chc_path).await?;
    ui::ok(&format!(
        "Rolled back checkpoint #{} ({} device(s) restored)",
        short_cp_id(&chc_path),
        results.len()
    ));
    Ok(())
}
