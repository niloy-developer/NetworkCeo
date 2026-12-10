use anyhow;
use std::io::{self, Write};
use std::time::Duration;
use zbus::{Connection, OwnedObjectPath, ObjectPath};
use crate::core::helper::{read_str, read_u32};
use crate::nm::active::ActiveConnectionProxy;
use crate::nm::{NmDeviceState, NmDeviceType};
use crate::nm::manager::NetworkManagerProxy;
use crate::nm::devices::{DeviceProxy, DeviceStatisticsProxy, DeviceWiredProxy};
use crate::nm::ip::Ip4ConfigProxy;
use crate::nm::settings::ConnectionProxy;

#[derive(Debug, Clone)]
pub struct DeviceRow {
    pub interface: String,
    pub dev_type: String,
    pub state: String,
    pub connection: String,
    pub ipv4: String,
    pub autoconnect: bool,
    pub managed: bool
}

// Helper fn
async fn find_device(conn: &Connection, iface: &str) -> anyhow::Result<OwnedObjectPath> {
    let nm = NetworkManagerProxy::new(conn).await?;

    for path in nm.get_all_devices().await? {
        let Ok(device) = DeviceProxy::builder(conn).path(&path).build().await else {
            continue;
        };
        if device.interface().await.ok().as_deref() == Some(iface) {
            return Ok(path);
        }
    }
    anyhow::bail!("No network device found with interface {iface}");
}

async fn read_device_ipv4(conn: &Connection, device: &DeviceProxy<'_>) -> (String, String) {
    let Ok(ip_path) = device.ip4_config().await else {
        return ("--".to_string(), "--".to_string());
    };
    if ip_path.as_str() == "/" {
        return ("--".to_string(), "--".to_string());
    }
    let Ok(ip4) = Ip4ConfigProxy::builder(conn).path(&ip_path).build().await else {
        return ("--".to_string(), "--".to_string());
    };
    let addr = match ip4.address_data().await.ok().and_then(|v| v.into_iter().next()) {
        Some(first) => {
            let ip = read_str(&first, "address");
            let prefix = read_u32(&first, "prefix", 0);
            format!("{ip}/{prefix}")
        }
        None => "--".to_string(),
    };
    let gw = ip4.gateway().await.ok()
        .filter(|g| !g.is_empty()).unwrap_or_else(|| "--".to_string());

    (addr, gw)
}

fn format_rate(bytes_per_sec: f64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    if bytes_per_sec >= GB {
        format!("{:.2} GB/s", bytes_per_sec/GB)
    } else if bytes_per_sec >= MB {
        format!("{:.2} MB/s", bytes_per_sec/MB)
    } else if bytes_per_sec >= KB {
        format!("{:.2} KB/s", bytes_per_sec/KB)
    } else {
        format!("{:.2} B/s", bytes_per_sec)
    }
}

pub async fn fetch_device(conn: &Connection, all: bool) -> anyhow::Result<Vec<DeviceRow>> {
    let nm = NetworkManagerProxy::new(conn).await?;
    let paths = if all {
        nm.get_all_devices().await?
    } else {
        nm.get_devices().await?
    };

    let mut rows = Vec::new();
    for path in paths {
        let Ok(device) = DeviceProxy::builder(conn).path(&path).build().await else {
            continue;
        };
        let interface = device.interface().await.unwrap_or_else(|_| "--".to_string());
        let dev_type = NmDeviceType::from_u32(device.device_type().await.unwrap_or(0))
            .map_or_else(|| "unknown".to_string(), |t| t.to_string());
        let state = NmDeviceState::from_u32(device.state().await.unwrap_or(0))
            .map_or_else(|| "unknown".to_string(), |t| t.to_string());

        let mut connection = "--".to_string();
        if let Ok(ac_path) = device.active_connection().await
            && ac_path.as_str()!= "/"
            && let Ok(ac) = ActiveConnectionProxy::builder(conn).path(&ac_path).build().await
            && let Ok(id) = ac.id().await 
            {
                connection = id;
            }

            let (ipv4, _gw) = read_device_ipv4(conn, &device).await;
            let autoconnect = device.autoconnect().await.unwrap_or(false);
            let managed = device.managed().await.unwrap_or(false);

            rows.push(DeviceRow{
                interface,
                dev_type,
                state,
                connection,
                ipv4,
                autoconnect,
                managed
            });
    }
    rows.sort_by(|a,b| a.interface.cmp(&b.interface));
    Ok(rows)
}


//Main fn
pub async fn device_list(conn: &Connection, all: bool) -> anyhow::Result<()> {
    let rows = fetch_device(conn, all).await?;
    if rows.is_empty() {
        println!("No network devices found");
        return Ok(());
    }
    println!(
        "{:<14} | {:<12} | {:<14} | {:<20} | {:<18} | AUTO",
        "DEVICE", "TYPE", "STATE", "CONNECTION", "IPV4"
    );
    for r in rows {
        println!(
            "{:<14} | {:<12} | {:<14} | {:<20} | {:<18} | {}",
            r.interface, r.dev_type, r.state, r.connection, r.ipv4, r.autoconnect
        );
    }
    Ok(())
}

pub async fn device_show (conn: &Connection, iface: &str) -> anyhow::Result<()> {

    let device_path = find_device(conn, iface).await?;
    let device = DeviceProxy::builder(conn).path(&device_path).build().await?;

    let raw_type = device.device_type().await?;
    let dev_type = NmDeviceType::from_u32(raw_type)
        .map_or_else(|| format!("unknown ({raw_type})"), |t| t.to_string());
    let state = NmDeviceState::from_u32(device.state().await?)
        .map_or_else(||"unknown".to_string(), |s| s.to_string());

    let (_state_code, reason_code) = device.state_reason().await?;

    let driver = device.driver().await.unwrap_or_else(|_| "--".to_string());
    let firmwear = device.firmware_version().await.ok()
        .filter(|f| !f.is_empty())
        .unwrap_or_else(|| "--".to_string());
    let hw_addr = device.hw_address().await
        .unwrap_or_else(|_| "--".to_string());
    let mtu = device.mtu().await.unwrap_or(0);
    let autoconnect = device.autoconnect().await.unwrap_or(false);
    let managed = device.managed().await.unwrap_or(false);
    let real = device.real().await.unwrap_or(false);
    let (ipv4, gateway) = read_device_ipv4(conn, &device).await;

    println!("===Device: {iface} ===");
    println!("Type:       {dev_type}");
    println!("State:      {state} (reason code: {reason_code})");
    println!("Driver:     {driver}");
    println!("Firmwear:   {firmwear}");
    println!("MAC Address:{hw_addr}");
    println!("MTU:        {mtu}");
    println!("Managed:    {managed} | Autoconnect: {autoconnect} | Physical: {real}");
    println!("IPv4:       {ipv4} | gateway: {gateway}");

    if raw_type == NmDeviceType::Ethernet as u32
        && let Ok(wired) = DeviceWiredProxy::builder(conn).path(&device_path).build().await
    {
        let carrier = wired.carrier().await.unwrap_or(false);
        let speed = wired.speed().await.unwrap_or(0);
        println!("---Ethernet---");
        println!("Cable:     {}", if carrier {"Plugged in"} else {"unplugged"});
        println!("Speed:     {speed}");
    }
    let mut avail_names = Vec::new();
    for con_path in device.available_connections().await.unwrap_or_default() {
        if let Ok(con) = ConnectionProxy::builder(conn).path(&con_path).build().await
        && let Ok(map) = con.get_settings().await
        && let Some(sec) = map.get("connection")
        {
            avail_names.push(read_str(sec, "id").to_string());
        }
    }
    println!(
        "profiles:  {}",
        if avail_names.is_empty() {
            "--".to_string()
        } else {
            avail_names.join(", ")
        }
    );
    Ok(())
}

pub async fn device_set (conn: &Connection, iface: &str, autoconnect: Option<bool>, managed: Option<bool>) -> anyhow::Result<()> {
    if autoconnect.is_none() && managed.is_none() {
        anyhow::bail!("Pass at least one flag");
    }

    let dev_path = find_device(conn, iface).await?;
    let device = DeviceProxy::builder(conn).path(&dev_path).build().await?;

    if let Some(auto) = autoconnect {
        device.set_autoconnect(auto).await?;
        println!("{iface}: autoconnect = {auto}");
    }
    if let Some(mng) = managed {
        device.set_managed(mng).await?;
        println!("{iface}: managed = {mng}");
    }
    Ok(())
}

pub async fn device_connect(conn: &Connection, iface: &str) -> anyhow::Result<()> {

    let nm =NetworkManagerProxy::new(conn).await?;
    let dev_path = find_device(conn, iface).await?;
    let any = ObjectPath::try_from("/")?;

    nm.activate_connection(&any, &dev_path, &any).await?;
    println!("Connecting device '{iface}'...");

    Ok(())
}

pub async fn device_disconnect(conn: &Connection, iface: &str) -> anyhow::Result<()> {
    let dev_path = find_device(conn, iface).await?;
    let device = DeviceProxy::builder(conn).path(&dev_path).build().await?;

    device.disconnect().await?;
    println!("Disconnected device '{iface}'");
    Ok(())
}

pub async fn device_delete(conn: &Connection, iface: &str) -> anyhow::Result<()> {
    let dev_path = find_device(conn, iface).await?;
    let device = DeviceProxy::builder(conn).path(&dev_path).build().await?;

    if device.real().await? {
        anyhow::bail!("Cannot delete physical hardwear device '{iface}' ( only virtual device can be deleted");
    }
    device.delete().await?;
    println!("Deleted virtual device '{iface}'");
    Ok(())
}

pub async fn device_lldp(conn: &Connection, iface: &str) -> anyhow::Result<()> {
    let dev_path = find_device(conn, iface).await?;
    let device = DeviceProxy::builder(conn).path(&dev_path).build().await?;

    let neighbors = device.lldp_neighbors().await?;
    if neighbors.is_empty() {
        println!("No LLDP neighbors found on '{iface}'");
        return Ok(());
    }

    for n in &neighbors {
        let switch = read_str(n, "system-name");
        let port = read_str(n, "port-id");
        let chassis = read_str(n, "chassis-id");
        let desc = read_str(n, "system-description");
        println!("Switch: {switch} | Port: {port} | Chassis: {chassis} | Info: {desc}");
    }
    Ok(())
}

pub async fn device_speed(conn: &Connection, iface: &str, interval_ms: u32) -> anyhow::Result<()> {
    let dev_path = find_device(conn, iface).await?;
    let stats = DeviceStatisticsProxy::builder(conn).path(&dev_path).build().await?;
    let rate_ms = interval_ms.max(250);
    stats.set_refresh_rate_ms(rate_ms).await?;

    let mut prev_rx = stats.rx_bytes().await?;
    let mut prev_tx = stats.tx_bytes().await?;
    let secs = rate_ms as f64 / 1000.0;
    println!("Monitoring '{iface}' every {rate_ms}ms (press Ctrl+C to stop)...");

    loop {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {
                println!("\nStopped monitoring '{iface}'");
                break;
            }
            _= tokio::time::sleep(Duration::from_millis(rate_ms as u64)) => {
                let rx = stats.rx_bytes().await?;
                let tx = stats.tx_bytes().await?;

                let rx_rate = rx.saturating_sub(prev_rx) as f64 / secs ;
                let tx_rate = tx.saturating_sub(prev_tx) as f64 / secs;
                prev_rx = rx;
                prev_tx = tx;

                println!(
                    "\r↓ {:<12} | ↑ {:<12}",
                    format_rate(rx_rate),
                    format_rate(tx_rate)
                );

                io::stdout().flush()?;
            }


        }
    }
    let _= stats.set_refresh_rate_ms(0).await;
    Ok(())
}