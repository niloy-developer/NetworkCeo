use std::io::{self, Write, IsTerminal};
use std::time::Duration;
use zbus::{Connection, OwnedObjectPath, ObjectPath};
use crate::core::helper::{read_str, read_u32};
use crate::nm::active::ActiveConnectionProxy;
use crate::nm::{NmDeviceState, NmDeviceType};
use crate::nm::manager::NetworkManagerProxy;
use crate::nm::devices::{DeviceProxy, DeviceStatisticsProxy, DeviceWiredProxy};
use crate::nm::ip::Ip4ConfigProxy;
use crate::nm::settings::ConnectionProxy;

use comfy_table::{Attribute, Cell, Color};
use crate::ui::{self, new_table};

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

struct CursorGuard(bool);

impl CursorGuard {
    fn hide(enabled: bool) -> Self {
        if enabled {
            let _ = io::stdout().write_all(b"\x1b[?25l");
            let _ = io::stdout().flush();
        }
        Self(enabled)
    }
}

impl Drop for CursorGuard {
    fn drop(&mut self) {
        if self.0 {
            let _ = io::stdout().write_all(b"\x1b[?25h");
            let _ = io::stdout().flush();
        }
    }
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
        ui::warn("No network devices found");
        return Ok(());
    }
    ui::print_header("Devices", &format!("({} found)", rows.len()));
    let mut table = ui::new_table(&["", "DEVICE", "TYPE", "STATE", "CONNECTION", "IPV4", "AUTO", "MANAGED"]);
    for r in rows {
        let (dot, state_cell) = ui::state_cells(&r.state);
        let ip_cell = if r.ipv4 == "--" {
            Cell::new("--").add_attribute(Attribute::Dim)
        } else {
            Cell::new(r.ipv4).fg(Color::Yellow)
        };
        let auto_cell = if r.autoconnect {
            Cell::new("yes").fg(Color::Green)
        } else {
            Cell::new("no").add_attribute(Attribute::Dim)
        };
        let managed_cell = if r.managed {
            Cell::new("yes").fg(Color::Green)
        } else {
            Cell::new("no").fg(Color::Red)
        };
        table.add_row(vec![
            dot,
            Cell::new(&r.interface).add_attribute(Attribute::Bold),
            Cell::new(ui::pretty_type(&r.dev_type)).fg(Color::Blue),
            state_cell,
            Cell::new(&r.connection),
            ip_cell,
            auto_cell,
            managed_cell
        ]);
    }
    println!("{table}");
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
    let firmware = device.firmware_version().await.ok()
        .filter(|f| !f.is_empty())
        .unwrap_or_else(|| "--".to_string());
    let hw_addr = device.hw_address().await
        .unwrap_or_else(|_| "--".to_string());
    let mtu = device.mtu().await.unwrap_or(0);
    let autoconnect = device.autoconnect().await.unwrap_or(false);
    let managed = device.managed().await.unwrap_or(false);
    let real = device.real().await.unwrap_or(false);
    let (ipv4, gateway) = read_device_ipv4(conn, &device).await;

    let mut pairs = vec![
        ("Type", dev_type),
        ("State",format!("{state} (reason code: {reason_code})")),
        ("Driver", driver),
        ("Firmware",  firmware),
        ("MAC Address", hw_addr),
        ("MTU", mtu.to_string()),
        ("Managed", format!("{managed} | Autoconnect: {autoconnect} | Physical: {real}")),
        ("IPv4", format!("{ipv4} | gateway: {gateway}"))

    ];

    if raw_type == NmDeviceType::Ethernet as u32
        && let Ok(wired) = DeviceWiredProxy::builder(conn).path(&device_path).build().await
    {
        let carrier = wired.carrier().await.unwrap_or(false);
        let speed = wired.speed().await.unwrap_or(0);
        pairs.push(("Cable", if carrier {"Plugged in".to_string()} else {"unplugged".to_string()}));
        pairs.push(("Speed", format!("{}, Mbps", speed)));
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
    pairs.push((
        "profiles",
        if avail_names.is_empty() {
            "--".to_string()
        } else {
            avail_names.join(", ")
        }
    ));
    ui::print_kv_card(&format!("Device {iface}"), &pairs);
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
        ui::ok(&format!("{iface}: autoconnect = {auto}"));
    }
    if let Some(mng) = managed {
        device.set_managed(mng).await?;
        ui::ok(&format!("{iface}: managed = {mng}"));
    }
    Ok(())
}

pub async fn device_connect(conn: &Connection, iface: &str) -> anyhow::Result<()> {

    let nm =NetworkManagerProxy::new(conn).await?;
    let dev_path = find_device(conn, iface).await?;
    let any = ObjectPath::try_from("/")?;

    nm.activate_connection(&any, &dev_path, &any).await?;
    ui::ok(&format!("Connecting device '{iface}'..."));

    Ok(())
}

pub async fn device_disconnect(conn: &Connection, iface: &str) -> anyhow::Result<()> {
    let dev_path = find_device(conn, iface).await?;
    let device = DeviceProxy::builder(conn).path(&dev_path).build().await?;

    device.disconnect().await?;
    ui::ok(&format!("Disconnected device '{iface}'"));
    Ok(())
}

pub async fn device_delete(conn: &Connection, iface: &str) -> anyhow::Result<()> {
    let dev_path = find_device(conn, iface).await?;
    let device = DeviceProxy::builder(conn).path(&dev_path).build().await?;

    if device.real().await? {
        anyhow::bail!("Cannot delete physical hardware device '{iface}' ( only virtual device can be deleted )");
    }
    device.delete().await?;
    ui::ok(&format!("Deleted virtual device '{iface}'"));
    Ok(())
}

pub async fn device_lldp(conn: &Connection, iface: &str) -> anyhow::Result<()> {
    let dev_path = find_device(conn, iface).await?;
    let device = DeviceProxy::builder(conn).path(&dev_path).build().await?;

    let neighbors = device.lldp_neighbors().await?;
    if neighbors.is_empty() {
        ui::warn(&format!("No LLDP neighbors found on '{iface}'"));
        return Ok(());
    }
    let mut table = new_table(&["SWITCH", "PORT", "CHASSIS", "INFO"]);
    for n in &neighbors {
        let switch = read_str(n, "system-name");
        let port = read_str(n, "port-id");
        let chassis = read_str(n, "chassis-id");
        let desc = read_str(n, "system-description");

        table.add_row(vec![
            Cell::new(switch).add_attribute(Attribute::Bold),
            Cell::new(port).fg(Color::Cyan),
            Cell::new(chassis).add_attribute(Attribute::Dim),
            Cell::new(desc)
        ]);
    }
    println!("{table}");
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

    let is_tty = io::stdout().is_terminal()
        && std::env::var("TERM").as_deref() != Ok("dumb");
    let _cursor = CursorGuard::hide(is_tty);

    let mut ticker = tokio::time::interval(Duration::from_millis(rate_ms as u64));
    ticker.tick().await; // consume immediate first tick

    let ctrl_c = tokio::signal::ctrl_c();
    tokio::pin!(ctrl_c);

    let mut prev_lines: usize = 0;

    loop {
        tokio::select! {
            _ = &mut ctrl_c => {
                break;
            }
            _ = ticker.tick() => {
                let rx = stats.rx_bytes().await?;
                let tx = stats.tx_bytes().await?;

                if prev_rx == 0 && prev_tx == 0 && (rx > 0 || tx > 0) {
                    prev_rx = rx;
                    prev_tx = tx;
                    continue;
                }

                let rx_rate = rx.saturating_sub(prev_rx) as f64 / secs;
                let tx_rate = tx.saturating_sub(prev_tx) as f64 / secs;
                prev_rx = rx;
                prev_tx = tx;

                if is_tty {
                    let mut table = ui::new_table(&[&format!("Live Speed • {iface}"), "Ctrl+C"]);
                    table.add_row(vec![
                        Cell::new("↓ Download").fg(Color::Green),
                        Cell::new(format!("{:<12}", format_rate(rx_rate)))
                            .fg(Color::Green)
                            .add_attribute(Attribute::Bold),
                    ]);
                    table.add_row(vec![
                        Cell::new("↑ Upload").fg(Color::Cyan),
                        Cell::new(format!("{:<12}", format_rate(tx_rate)))
                            .fg(Color::Cyan)
                            .add_attribute(Attribute::Bold),
                    ]);

                    let rendered = table.to_string();
                    let mut frame = String::new();
                    if prev_lines > 0 {
                        frame.push_str(&format!("\x1b[{prev_lines}A\r"));
                    }
                    for line in rendered.lines() {
                        frame.push_str(line);
                        frame.push_str("\x1b[K\n");
                    }

                    io::stdout().write_all(frame.as_bytes())?;
                    io::stdout().flush()?;
                    prev_lines = rendered.lines().count();
                } else {
                    println!(
                        "↓ {:<12} | ↑ {:<12}",
                        format_rate(rx_rate),
                        format_rate(tx_rate)
                    );
                }
            }
        }
    }

    drop(_cursor);
    let _ = stats.set_refresh_rate_ms(0).await;
    ui::ok(&format!("Stopped monitoring '{iface}'."));
    Ok(())
}