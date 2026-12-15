use std::collections::HashMap;

use comfy_table::{Attribute, Cell, Color};

use zbus::{Connection, OwnedObjectPath, Variant, ObjectPath};
use anyhow;
use crate::core::helper::{to_borrowed, read_str, set_str};
use crate::nm::{NmDeviceType, NmSettingsUpdate2Flags};
use crate::nm::manager::NetworkManagerProxy;
use crate::nm::settings::{SettingsMap, SettingsProxy, ConnectionProxy};
use crate::nm::devices::{DeviceWirelessProxy, DeviceProxy, AccessPointProxy};
use crate::ui;

//Helper fn
async fn find_wifi_device (conn: &Connection) -> anyhow::Result<OwnedObjectPath> {
    let nm = NetworkManagerProxy::new(conn).await?;

    if !nm.wireless_hardware_enabled().await? {
        anyhow::bail!("Wifi hw off");
    }
    if !nm.wireless_enabled().await? {
        anyhow::bail!("Wifi radio is off turn it on");
    }

    for device_path in nm.get_devices().await? {
        let device = DeviceProxy::builder(conn)
            .path(&device_path)
            .build()
            .await?;
        if device.device_type().await? == NmDeviceType::Wifi as u32 {
            return Ok(device_path);
        }
    }
    anyhow::bail!("No wifi device found");
}

// main fn start
pub async fn wifi_scan (conn: &Connection) -> anyhow::Result<()> {
    let device_path = find_wifi_device(conn).await?;
    let wifi = DeviceWirelessProxy::builder(conn)
        .path(&device_path)
        .build()
        .await?;

    wifi.request_scan(HashMap::new()).await?;

    let active_ap = wifi.active_access_point().await?;
    let mut aps: Vec<(bool, String, u8, &'static str)> = Vec::new();

    for ap_path in wifi.access_points().await? {
        let ap = AccessPointProxy::builder(conn)
            .path(&ap_path)
            .build()
            .await?;
        let ssid_bites = ap.ssid().await?;
        let ssid = String::from_utf8_lossy(&ssid_bites);
        if ssid.is_empty() {
            continue;
        }

        let strength = ap.strength().await?;
        let freq = ap.frequency().await?;
        let band = if freq >= 5900 {"6G"} else if freq >= 5000 {"5G"} else {"2.4G"};
        let is_active = ap_path == active_ap;

        aps.push((is_active, ssid.to_string(), strength, band));
    }
         if aps.is_empty() {
            ui::warn("No Wi-Fi network found");
            return Ok(());
        }

        aps.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.2.cmp(&a.2)));

        ui::print_header(&format!("{} Wi-Fi Scan", ui::icons::WIFI), &format!("({} networks)", aps.len()));
        let mut table = ui::new_table(&["", "SSID", "SIGNAL", "BAND"]);
    for (is_active, ssid, strength, band) in aps {
         let (dot, ssid_cell) = if is_active {
            (
                Cell::new(ui::icons::ACTIVE).fg(Color::Green),
                Cell::new(ssid).fg(Color::Green).add_attribute(Attribute::Bold)
            )
         } else {
            (Cell::new(""), Cell::new(ssid))
         };

         let band_color = if band == "2.4G" {Color::Yellow} else {Color::Cyan};
        table.add_row(vec![
            dot,
            ssid_cell,
            ui::signal_cell(strength),
            Cell::new(band).fg(band_color)
        ]);
    }
        
    println!("{table}");
    Ok(())
}

pub async fn wifi_connect(conn: &Connection, ssid: &str, password: Option<&str>) -> anyhow::Result<()> {
    let device_path = find_wifi_device(conn).await?;
    let nm = NetworkManagerProxy::new(conn).await?;
    let stt = SettingsProxy::new(conn).await?;
    let any = ObjectPath::try_from("/")?;

    for path in stt.list_connections().await? {
        let con = ConnectionProxy::builder(conn)
            .path(&path)
            .build()
            .await?;
        let map = con.get_settings().await?;
        if let Some(wifi_sec) = map.get("802-11-wireless")
            && let Some(raw_ssid) = wifi_sec.get("ssid").and_then(|v| Vec::<u8>::try_from(v.clone()).ok())
            && raw_ssid == ssid.as_bytes()
        {
            nm.activate_connection(&path, &device_path, &any).await?;
            ui::ok(&format!("connected to saved Wifi: {ssid}"));
            return Ok(());
        }
    }

    let mut map : SettingsMap = HashMap::new();
    set_str(&mut map, "connection", "id", ssid)?;
    set_str(&mut map, "connection", "type", "802-11-wireless")?;
    set_str(&mut map, "802-11-wireless", "mode", "infrastructure")?;

    let ssid_bytes = Variant::from(ssid.as_bytes().to_vec()).try_into_owned()?;
    map.entry("802-11-wireless".into())
    .or_default()
    .insert("ssid".into(), ssid_bytes);

    if let Some(pass) = password {
        set_str(&mut map, "802-11-wireless-security", "key-mgmt", "wpa-psk")?;
        set_str(&mut map, "802-11-wireless-security", "psk", pass)?;
    }

    nm.add_and_activate_connection(to_borrowed(&map), &device_path, &any).await?;
    ui::ok(&format!("Connected to {ssid}"));

    Ok(())
}

pub async fn wifi_disconnect(conn: &Connection) -> anyhow::Result<()> {
    let device_path = find_wifi_device(conn).await?;
    let device = DeviceProxy::builder(conn).path(&device_path).build().await?;
    device.disconnect().await?;
    ui::ok("Disconnected from Wi-Fi.");
    Ok(())
}

pub async fn wifi_forget(conn: &Connection, ssid: &str) -> anyhow::Result<()> {
    let stt = SettingsProxy::new(conn).await?;

    for path in stt.list_connections().await? {
        let con = ConnectionProxy::builder(conn)
            .path(&path)
            .build()
            .await?;
        let map = con.get_settings().await?;

        if let Some(wifi_sec) = map.get("802-11-wireless")
            && let Some(raw_ssid) = wifi_sec.get("ssid").and_then(|v| Vec::<u8>::try_from(v.clone()).ok())
            && raw_ssid == ssid.as_bytes()
        {
            con.delete().await?;
            ui::ok(&format!("Forgot Wi-Fi '{ssid}'"))
        }
    }
    Ok(())
}

pub async fn wifi_hotspot(conn: &Connection, ssid: &str, password: &str, band: &str) -> anyhow::Result<()> {
    if password.len() < 8 {
        anyhow::bail!("Hotspot Password must be 8 digit long");
    }
    let device_path = find_wifi_device(conn).await?;
    let nm = NetworkManagerProxy::new(conn).await?;
    let any = ObjectPath::try_from("/")?;

    let mut map: SettingsMap = HashMap::new();
    let ssid_bytes = Variant::from(ssid.as_bytes().to_vec()).try_into_owned()?;

    set_str(&mut map, "connection", "id", "nccli-hotspot")?;
    set_str(&mut map, "connection", "type", "802-11-wireless")?;
    map.entry("connection".into())
        .or_default()
        .insert("autoconnect".into(), Variant::from(false).try_into_owned()?);

    set_str(&mut map, "802-11-wireless", "mode", "ap")?;
    set_str(&mut map, "802-11-wireless", "band", band)?;
    map.entry("802-11-wireless".into())
        .or_default()
        .insert("ssid".into(), ssid_bytes);


    set_str(&mut map, "802-11-wireless-security", "key-mgmt", "wpa-psk")?;
    set_str(&mut map, "802-11-wireless-security", "psk", password)?;


    set_str(&mut map, "ipv4", "method", "shared")?;
    set_str(&mut map, "ipv6", "method", "disabled")?;

    nm.add_and_activate_connection(to_borrowed(&map), &device_path, &any).await?;
    ui::ok(&format!("{} Hotspot '{ssid}' is ON (band: {band})", ui::icons::HOTSPOT));
    Ok(())
}

pub async fn wifi_hotspot_edit(conn: &Connection, new_ssid: Option<&str>, new_password: Option<&str>) -> anyhow::Result<()> {
    let stt = SettingsProxy::new(conn).await?;

    for path in stt.list_connections().await? {
        let con = ConnectionProxy::builder(conn)
            .path(&path)
            .build()
            .await?;

        let mut map = con.get_settings().await?;
        let is_hotspot = map
            .get("connection")
            .and_then(|c| c.get("id"))
            .and_then(|v| v.downcast_ref::<&str>().ok())
            == Some("nccli-hotspot");

        if !is_hotspot {
            continue;
        }

        if let Some(ssid) = new_ssid {
            let ssid_bytes = Variant::from(ssid.as_bytes().to_vec()).try_into_owned()?;
            map.entry("802-11-wireless".into())
                .or_default()
                .insert("ssid".into(), ssid_bytes);
        }

        if let Some(pass) = new_password {
            if pass.len() < 8 {
                anyhow::bail!("Hotspot password must be 8 characters");
            }
            set_str(&mut map, "802-11-wireless-security", "key-mgmt", "wpa-psk")?;
            set_str(&mut map, "802-11-wireless-security", "psk", pass)?;
        }

        let flags = NmSettingsUpdate2Flags::TO_DISK.bits();
        con.update2(to_borrowed(&map), flags, HashMap::new()).await?;
        ui::ok("Hotspot setting updated. Restart hotspot to apply");
        return Ok(());
    }

    anyhow::bail!("No saved 'nccli-hotspot' profile found. start a hotspot first");
}

pub async fn wifi_hotspot_pass_show(conn: &Connection) -> anyhow::Result<()> {
    let stt = SettingsProxy::new(conn).await?;

    for path in stt.list_connections().await? {
        let con = ConnectionProxy::builder(conn)
            .path(&path)
            .build()
            .await?;

        let map = con.get_settings().await?;
        let is_hotspot = map.get("connection")
            .and_then(|c| c.get("id"))
            .and_then(|v| v.downcast_ref::<&str>().ok())
            == Some("nccli-hotspot");

        if !is_hotspot {
            continue;
        }

        let secrets = con.get_secrets("802-11-wireless-security").await?;
        if let Some(sec) = secrets.get("802-11-wireless-security") {
            let pass = read_str(sec, "psk");
            ui::ok(&format!("Hotspot password: {pass}"));
            return Ok(());
        }
    }
    anyhow::bail!("No saved 'nccli-hotspot' profile found");
}