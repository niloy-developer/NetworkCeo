use std::collections::HashMap;
use zbus::{OwnedVariant, Variant, Connection};
use crate::nm::settings::SettingsMap;
use crate::nm::manager::NetworkManagerProxy;
use crate::nm::devices::DeviceProxy;
use crate::nm::active::ActiveConnectionProxy;


pub fn read_str<'a>(section: &'a HashMap<String, OwnedVariant>, key: &str) -> &'a str {
    section
        .get(key)
        .and_then(|v| v.downcast_ref::<&str>().ok())
        .unwrap_or("--")
}

pub fn read_bool(section: &HashMap<String, OwnedVariant>, key: &str, default: bool) -> bool {
    section
        .get(key)
        .and_then(|v| v.downcast_ref::<bool>().ok())
        .unwrap_or(default)
}

pub fn read_i32(section: &HashMap<String, OwnedVariant>, key: &str, default: i32) -> i32 {
    section
        .get(key)
        .and_then(|v| v.downcast_ref::<i32>().ok())
        .unwrap_or(default)
}

pub fn read_u32(section: &HashMap<String, OwnedVariant>, key: &str, default: u32) -> u32 {
    section
        .get(key)
        .and_then(|v| v.downcast_ref::<u32>().ok())
        .unwrap_or(default)
}

pub fn read_str_list(section: &HashMap<String, OwnedVariant>, key: &str) -> Vec<String> {
section
        .get(key)
        .and_then(|v| Vec::<String>::try_from(v.clone()).ok())
        .unwrap_or_default()
}

pub fn set_str(map: &mut SettingsMap, section: &str, key: &str, val: &str) -> anyhow::Result<()>{
    let owned = Variant::from(val).try_into_owned()?;
    map.entry(section.to_string())
        .or_default()
        .insert(key.to_string(), owned);

    Ok(())
}

pub fn to_borrowed(map: &SettingsMap) -> HashMap<&str , HashMap<&str, &Variant<'_> >> {
    map.iter()
        .map(|(section, key)|{
            let inner = key.iter().map(|(k,v)| (k.as_str(), &**v)).collect();
            (section.as_str(), inner)
        })
        .collect()
}

pub async fn reapply_if_active(conn: &Connection, uuid: &str) -> anyhow::Result<()> {
    let nm = NetworkManagerProxy::new(conn).await?;
    for ac in nm.active_connections().await? {
        let ac = ActiveConnectionProxy::builder(conn)
            .path(&ac)
            .build()
            .await?;
        if ac.uuid().await? == uuid {
            if let Some(device_path) = ac.devices().await?.first() {
                let device = DeviceProxy::builder(conn).path(device_path).build().await?;

                device.reapply(HashMap::new(), 0, 0).await?
            }
            break;
        }

    }
    Ok(())
}