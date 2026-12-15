use std::collections::HashMap;
use std::net::Ipv4Addr;

use comfy_table::{Attribute, Cell, Color};

use crate::core::helper::{
    read_bool, read_i32, read_str, read_u32, reapply_if_active, set_str, to_borrowed,
};
use crate::nm::active::ActiveConnectionProxy;
use crate::nm::devices::DeviceProxy;
use crate::nm::ip::Ip4ConfigProxy;
use crate::nm::manager::NetworkManagerProxy;
use crate::nm::settings::{ConnectionProxy, SettingsMap, SettingsProxy};
use crate::nm::{NmActiveConnectionState, NmConnectivityState, NmSettingsUpdate2Flags};
use crate::ui;
use anyhow;
use zbus::{Connection, ObjectPath, OwnedObjectPath, Variant};

// Helper Struct data for future ratatui
pub struct ResolvedProfile {
    pub path: OwnedObjectPath,
    pub name: String,
    pub uuid: String,
}

#[derive(Debug, Clone)]
pub struct ConnectionRow {
    pub name: String,
    pub uuid: String,
    pub con_type: String,
    pub state: String,
    pub device: String,
    pub ipv4: String,
    pub is_active: bool,
}

pub struct ActiveMeta {
    pub state: String,
    pub device: String,
    pub ipv4: String,
}

#[derive(Default)]
pub struct ModifyOptions<'a> {
    pub new_name: Option<&'a str>,
    pub autoconnect: Option<bool>,
    pub priority: Option<i32>,
    pub iface: Option<&'a str>,
    pub mtu: Option<u32>,
    pub dhcp: bool,
    pub static_ip: Option<&'a str>,
    pub gateway: Option<&'a str>,
}


// Helper fn
async fn resolved_profile(conn: &Connection, target: &str) -> anyhow::Result<ResolvedProfile> {
    let stt = SettingsProxy::new(conn).await?;

    match stt.get_connection_by_uuid(target).await {
        Ok(path) => {
            let con = ConnectionProxy::builder(conn).path(&path).build().await?;
            let map = con.get_settings().await?;
            let name = map
                .get("connection")
                .map(|s| read_str(s, "id").to_string())
                .unwrap_or_else(|| target.to_string());

            return Ok(ResolvedProfile {
                path,
                name,
                uuid: target.to_string(),
            });
        }
        Err(zbus::Error::MethodError(name, _, _))
            if name.as_str() == "org.freedesktop.NetworkManager.Settings.InvalidConnection" => {}
        Err(e) => return Err(e.into()),
    }

    let mut matches = Vec::new();
    for path in stt.list_connections().await? {
        let Ok(con) = ConnectionProxy::builder(conn).path(&path).build().await else {
            continue;
        };
        let Ok(map) = con.get_settings().await else {
            continue;
        };
        if let Some(sec) = map.get("connection") {
            let name = read_str(sec, "id");
            let uuid = read_str(sec, "uuid");
            if name == target {
                matches.push(ResolvedProfile {
                    path,
                    name: name.to_string(),
                    uuid: uuid.to_string(),
                });
            }
        }
    }
    match matches.len() {
        0 => anyhow::bail!("No saved connection found matching {target}"),
        1 => Ok(matches.remove(0)),
        _ => {
            let list: Vec<String> = matches
                .iter()
                .map(|m| format!(" - {} ({})", m.name, m.uuid))
                .collect();
            anyhow::bail!(
                "Multipile connection are named '{target}'. Pass the UUID insted:\n{}",
                list.join("\n")
            )
        }
    }
}

async fn read_live_ipv4(conn: &Connection, ac: &ActiveConnectionProxy<'_>) -> String {
    let Ok(ip_path) = ac.ip4_config().await else {
        return "--".to_string();
    };
    if ip_path.as_str() == "/" {
        return "--".to_string();
    }
    let Ok(ip4) = Ip4ConfigProxy::builder(conn).path(&ip_path).build().await else {
        return "--".to_string();
    };
    let Ok(addrs) = ip4.address_data().await else {
        return "--".to_string();
    };
    let Some(first) = addrs.first() else {
        return "--".to_string();
    };

    let addr = read_str(first, "address");
    let prefix = read_u32(first, "prefix", 0);
    format!("{addr}/{prefix}")
}

async fn fetch_connection(
    conn: &Connection,
    active_only: bool,
) -> anyhow::Result<Vec<ConnectionRow>> {
    let nm = NetworkManagerProxy::new(conn).await?;
    let stt = SettingsProxy::new(conn).await?;

    let mut active_map: HashMap<String, ActiveMeta> = HashMap::new();
    for ac_path in nm.active_connections().await? {
        let Ok(ac) = ActiveConnectionProxy::builder(conn)
            .path(&ac_path)
            .build()
            .await
        else {
            continue;
        };
        let Ok(uuid) = ac.uuid().await else { continue };

        let state = NmActiveConnectionState::from_u32(ac.state().await.unwrap_or(0))
            .map_or("unknown", |s| s.as_str())
            .to_string();

        let mut device = "--".to_string();
        if let Ok(devs) = ac.devices().await
            && let Some(dev_path) = devs.first()
            && let Ok(dev) = DeviceProxy::builder(conn).path(dev_path).build().await
            && let Ok(iface) = dev.interface().await
        {
            device = iface;
        }

        let ipv4 = read_live_ipv4(conn, &ac).await;
        active_map.insert(
            uuid,
            ActiveMeta {
                state,
                device,
                ipv4,
            },
        );
    }

    let mut rows = Vec::new();
    for path in stt.list_connections().await? {
        let Ok(con) = ConnectionProxy::builder(conn).path(&path).build().await else {
            continue;
        };
        let Ok(map) = con.get_settings().await else {
            continue;
        };
        let Some(sec) = map.get("connection") else {
            continue;
        };
        let uuid = read_str(sec, "uuid").to_string();
        let live = active_map.get(&uuid);

        if active_only && live.is_none() {
            continue;
        }

        rows.push(ConnectionRow {
            name: read_str(sec, "id").to_string(),
            con_type: read_str(sec, "type").to_string(),
            is_active: live.is_some(),
            state: live.map_or("inactive".to_string(), |m| m.state.clone()),
            device: live.map_or_else(
                || read_str(sec, "interface-name").to_string(),
                |m| m.device.clone(),
            ),
            ipv4: live.map_or("--".to_string(), |m| m.ipv4.clone()),
            uuid,
        });
    }

    rows.sort_by(|a, b| {
        b.is_active
            .cmp(&a.is_active)
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(rows)
}

fn apply_static_ipv4(
    map: &mut SettingsMap,
    cidr: &str,
    gateway: Option<&str>,
) -> anyhow::Result<()> {
    let (ip_str, prefix_str) = cidr
        .split_once("/")
        .ok_or_else(|| anyhow::anyhow!("IP must be in CIDR format (e.g. 192.168.1.50/24)"))?;
    let ip: Ipv4Addr = ip_str
        .parse()
        .map_err(|_| anyhow::anyhow!("Invalid IPv4 Address: '{ip_str}'"))?;
    let prefix: u32 = prefix_str
        .parse()
        .map_err(|_| anyhow::anyhow!("Invalid Prefix length: '{prefix_str}'"))?;
    if prefix > 32 {
        anyhow::bail!("IPv4 prefex must be between 0 and 32");
    }

    let mut entry: HashMap<&str, Variant<'_>> = HashMap::new();
    entry.insert("address", Variant::from(ip.to_string()));
    entry.insert("prefix", Variant::from(prefix));
    let addr_data = Variant::from(vec![entry]).try_into_owned()?;

    set_str(map, "ipv4", "method", "manual")?;
    let ipv4 = map.entry("ipv4".into()).or_default();
    ipv4.remove("addresses");
    ipv4.insert("address-data".into(), addr_data);

    if let Some(gw) = gateway {
        let gw_ip: Ipv4Addr = gw
            .parse()
            .map_err(|_| anyhow::anyhow!("Invalid gateway IPv4: '{gw}'"))?;
        set_str(map, "ipv4", "gateway", &gw_ip.to_string())?;
    }
    Ok(())
}

// Main fn's
pub async fn list_cn(conn: &Connection, active: bool) -> anyhow::Result<()> {
    let rows = fetch_connection(conn, active).await?;
    if rows.is_empty() {
        ui::warn("No connection found.");
        return Ok(());
    }
    let active_count = rows.iter().filter(|r| r.is_active).count();
    ui::print_header("Connections", &format!("({active_count} active / {} total)", rows.len()));

    let show_uuid = ui::term_width() >= 105;
    let mut headers = vec!["", "NAME", "TYPE", "STATE", "DEVICE", "IPV4"];
    if show_uuid {
        headers.push("UUID");
    }

    let mut table = ui::new_table(&headers);

    for r in rows {
        let (dot, state_cell) = ui::state_cells(&r.state);
        let name_cell = if r.is_active {
            Cell::new(&r.name).add_attribute(Attribute::Bold)
        } else {
            Cell::new(&r.name).add_attribute(Attribute::Dim)
        };
        let ip_cell = if r.ipv4 == "--" {
            Cell::new("--").add_attribute(Attribute::Dim)
        } else {
            Cell::new(r.ipv4).fg(Color::Yellow)
        };
        let mut row = vec![
            dot,
            name_cell,
            Cell::new(ui::pretty_type(&r.con_type)).fg(Color::Blue),
            state_cell,
            Cell::new(&r.device),
            ip_cell
        ];
        if show_uuid {
            row.push(Cell::new(&r.uuid).add_attribute(Attribute::Dim));
        }

        table.add_row(row);
    }
    println!("{table}");
    Ok(())
}

pub async fn show_cn(conn: &Connection, target: &str) -> anyhow::Result<()> {
    let prof = resolved_profile(conn, target).await?;
    let con = ConnectionProxy::builder(conn)
        .path(&prof.path)
        .build()
        .await?;
    let map = con.get_settings().await?;

    let filename = con.filename().await.unwrap_or_else(|_| "--".to_string());
    let unsaved = con.unsaved().await.unwrap_or(false);

    let mut pairs = vec![
        ("UUID", prof.uuid.clone()),
        ("File", format!("{filename}{}",  if unsaved { " (unsaved)" } else { "" }))
    ];

    if let Some(sec) = map.get("connection") {
        pairs.push(("Type", ui::pretty_type(read_str(sec, "type"))));
        pairs.push(("Interface", read_str(sec, "interface-name").to_string()));
        pairs.push(("Autoconnect", read_bool(sec, "autoconnect", true).to_string()));
        pairs.push(("Priority", read_i32(sec, "autoconnect-priority", 0).to_string()));
    }
    if let Some(ipv4) = map.get("ipv4") {
        pairs.push(("IPv4 method", read_str(ipv4, "method").to_string()));
        let gw = read_str(ipv4, "gateway");
        if gw != "--" {
            pairs.push(("Static GW", gw.to_string()));
        }
    }

    let nm = NetworkManagerProxy::new(conn).await?;
    for ac_path in nm.active_connections().await? {
        let Ok(ac) = ActiveConnectionProxy::builder(conn)
            .path(&ac_path)
            .build()
            .await
        else {
            continue;
        };

        if ac.uuid().await.ok().as_deref() == Some(prof.uuid.as_str()) {
            let state = NmActiveConnectionState::from_u32(ac.state().await.unwrap_or(0))
                .map_or("unknown", |s| s.as_str());
            let live_ip = read_live_ipv4(conn, &ac).await;

            let mut live_gw = "--".to_string();
            if let Ok(ip_path) = ac.ip4_config().await
                && ip_path.as_str() != "/"
                && let Ok(ip4) = Ip4ConfigProxy::builder(conn).path(&ip_path).build().await
                && let Ok(gw) = ip4.gateway().await
                && !gw.is_empty()
            {
                live_gw = gw;
            }
            pairs.push(("State", state.to_string()));
            pairs.push(("Live IP", live_ip.to_string()));
            pairs.push(("Live GW", live_gw.to_string()));
            break;
        }
    }
    ui::print_kv_card(&format!("Profile: {}", prof.name), &pairs);
    Ok(())
}

pub async fn clone_cn(conn: &Connection, target: &str, new_name: &str) -> anyhow::Result<()> {
    let prof = resolved_profile(conn, target).await?;
    let stt = SettingsProxy::new(conn).await?;
    let con = ConnectionProxy::builder(conn)
        .path(&prof.path)
        .build()
        .await?;

    let mut map = con.get_settings().await?;
    set_str(&mut map, "connection", "id", new_name)?;
    if let Some(sec) = map.get_mut("connection") {
        sec.remove("uuid");
        sec.remove("timestamp");
    }

    let new_path = stt.add_connection(to_borrowed(&map)).await?;
    ui::ok(&format!("Cloned '{}' -> '{}'  ({new_path})", prof.name, new_name));
    Ok(())
}

pub async fn create_cn(
    conn: &Connection,
    name: &str,
    conn_type: &str,
    iface: Option<&str>,
    ip_cidr: Option<&str>,
    gateway: Option<&str>,
) -> anyhow::Result<()> {
    let stt = SettingsProxy::new(conn).await?;
    let mut map: SettingsMap = HashMap::new();

    let nm_type = match conn_type {
        "ethernet" | "eth" => "802-3-ethernet",
        "wifi" | "wireless" => "802-11-wireless",
        other => other,
    };

    set_str(&mut map, "connection", "id", name)?;
    set_str(&mut map, "connection", "type", nm_type)?;
    if let Some(ifname) = iface {
        set_str(&mut map, "connection", "interface-name", ifname)?;
    }
    if let Some(cidr) = ip_cidr {
        apply_static_ipv4(&mut map, cidr, gateway)?;
    } else {
        set_str(&mut map, "ipv4", "method", "auto")?;
    }

    let new_path = stt.add_connection(to_borrowed(&map)).await?;
    ui::ok(&format!("Created connection '{name}' ({nm_type}) at {new_path}"));
    Ok(())
}

pub async fn modify_cn(
    conn: &Connection,
    target: &str,
    opts: ModifyOptions<'_>,
) -> anyhow::Result<()> {
    let prof = resolved_profile(conn, target).await?;
    let con = ConnectionProxy::builder(conn)
        .path(&prof.path)
        .build()
        .await?;
    let mut map = con.get_settings().await?;

    if let Some(name) = opts.new_name {
        set_str(&mut map, "connection", "id", name)?;
    }
    if let Some(auto) = opts.autoconnect {
        map.entry("connection".into())
            .or_default()
            .insert("autoconnect".into(), Variant::from(auto).try_into_owned()?);
    }
    if let Some(prio) = opts.priority {
        map.entry("connection".into()).or_default().insert(
            "autoconnect-priority".into(),
            Variant::from(prio).try_into_owned()?,
        );
    }
    if let Some(ifname) = opts.iface {
        if ifname.is_empty() || ifname == "none" {
            if let Some(sec) = map.get_mut("connection") {
                sec.remove("interface-name");
            }
        } else {
            set_str(&mut map, "connection", "interface-name", ifname)?;
        }
    }
    if let Some(mtu) = opts.mtu {
        let conn_type = map
            .get("connection")
            .map(|s| read_str(s, "type").to_string())
            .unwrap_or_default();
        let mtu_section = match conn_type.as_str() {
            "802-11-wireless" => "802-11-wireless",
            _ => "802-3-ethernet",
        };
        map.entry(mtu_section.into())
            .or_default()
            .insert("mtu".into(), Variant::from(mtu).try_into_owned()?);
    }
    if opts.dhcp {
        set_str(&mut map, "ipv4", "method", "auto")?;
        if let Some(ipv4) = map.get_mut("ipv4") {
            ipv4.remove("addresses");
            ipv4.remove("address-data");
            ipv4.remove("gateway");
        }
    } else if let Some(cidr) = opts.static_ip {
        apply_static_ipv4(&mut map, cidr, opts.gateway)?;
    } else if let Some(gw) = opts.gateway {
        let gw_ip: Ipv4Addr = gw.parse()?;
        set_str(&mut map, "ipv4", "gateway", &gw_ip.to_string())?;
    }

    let flags = NmSettingsUpdate2Flags::TO_DISK.bits();
    con.update2(to_borrowed(&map), flags, HashMap::new())
        .await?;

    if let Err(e) = reapply_if_active(conn, &prof.uuid).await {
        ui::warn(&format!("Saved '{}', but reconnect to apply live changes ({e})",
            prof.name));
    } else {
        ui::ok(&format!("Updated '{}'", prof.name));
    }
    Ok(())
}

pub async fn on_cn(conn: &Connection, id: &str) -> anyhow::Result<()> {
    let prof = resolved_profile(conn, id).await?;
    let nm = NetworkManagerProxy::new(conn).await?;
    let any = ObjectPath::try_from("/")?;

    nm.activate_connection(&prof.path, &any, &any).await?;
    ui::ok(&format!("Activated '{}' ({})", prof.name, prof.uuid));

    Ok(())
}

pub async fn off_cn(conn: &Connection, id: &str) -> anyhow::Result<()> {
    let nm = NetworkManagerProxy::new(conn).await?;
    let mut found = false;

    for path in nm.active_connections().await? {
        let Ok(ac) = ActiveConnectionProxy::builder(conn)
            .path(&path)
            .build()
            .await
        else {
            continue;
        };

        let uuid = ac.uuid().await?;
        let name = ac.id().await?;

        if uuid == id || name == id {
            nm.deactivate_connection(&path).await?;
            ui::ok(&format!("Deactivated '{name}' ({uuid})"));
            found = true;
        }
    }
    if !found {
            anyhow::bail!("No active connection found matching '{id}'");
        }
    Ok(())
}

pub async fn delete_cn(conn: &Connection, id: &str) -> anyhow::Result<()> {
    let prof = resolved_profile(conn, id).await?;
    let con = ConnectionProxy::builder(conn)
        .path(&prof.path)
        .build()
        .await?;
    con.delete().await?;
    ui::ok(&format!("Deleted {} ({})", prof.name, prof.uuid));

    Ok(())
}

pub async fn switch_cn(conn: &Connection, id: &str, keep: &[String]) -> anyhow::Result<()> {
    let prof = resolved_profile(conn, id).await?;
    let nm = NetworkManagerProxy::new(conn).await?;
    let mut to_off_con: Vec<OwnedObjectPath> = Vec::new();

    for path in nm.active_connections().await? {
        let Ok(ac) = ActiveConnectionProxy::builder(conn)
            .path(&path)
            .build()
            .await
        else {
            continue;
        };
        let uuid = ac.uuid().await?;
        let name = ac.id().await?;

        if uuid == prof.uuid {
            ui::warn(&format!("Connection '{}' is already active", prof.name));
            return Ok(());
        }
        let is_activated = ac.state().await? == NmActiveConnectionState::Activated as u32;
        let is_loopback = ac.type_().await? == "loopback";
        let is_kept = keep.iter().any(|k| k == &uuid || k == &name);

        if is_activated && !is_loopback && !is_kept {
            to_off_con.push(path);
        }
    }
    let any = ObjectPath::try_from("/")?;
    nm.activate_connection(&prof.path, &any, &any).await?;
    for path in to_off_con {
        let _ = nm.deactivate_connection(&path).await;
    }
    ui::ok(&format!("Switched to '{}' ({})", prof.name, prof.uuid));

    Ok(())
}

pub async fn air_cn(conn: &Connection) -> anyhow::Result<()> {
    let nm = NetworkManagerProxy::new(conn).await?;
    let next = !nm.networking_enabled().await?;
    nm.enable(next).await?;
    ui::ok(&format!(
        "Networking {}",
        if next {
            "ENABLED"
        } else {
            "DISABLED (airplane mode)"
        })
    );
    Ok(())
}

pub async fn reload_cn(
    conn: &Connection,
    all: bool,
    conf: bool,
    dns: bool,
    profiles: bool,
) -> anyhow::Result<()> {
    if !all && !conf && !dns && !profiles {
        anyhow::bail!("specify atleast one target");
    }
    let nm = NetworkManagerProxy::new(conn).await?;

    if all {
        nm.reload(0x0).await?;
        ui::ok("Reloaded All NetworkManager config & Dns");
    } else if conf || dns {
        let mut flags = 0u32;
        if conf {
            flags |= 0x1;
        }
        if dns {
            flags |= 0x4;
        }
        nm.reload(flags).await?;
        ui::ok(&format!("Reloaded NetworkManager (flags: 0x{flags:x})"));
    }
    if profiles {
        let stt = SettingsProxy::new(conn).await?;
        stt.reload_connections().await?;
        ui::ok("Realoaded saved connection from disk");
    }
    Ok(())
}

pub async fn check_cn(conn: &Connection) -> anyhow::Result<()> {
    let nm = NetworkManagerProxy::new(conn).await?;
    let state = NmConnectivityState::from_u32(nm.check_connectivity().await?)
        .map_or("unknown", |s| s.as_str());
    ui::ok(&format!("Connectivity: {state}"));
    Ok(())
}
