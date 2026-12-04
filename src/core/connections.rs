use crate::nm::settings::{SettingsProxy, ConnectionProxy};
// use crate::nm::connection::ConnectionProxy;
// use crate::nm::network_manager::NetworkManagerProxy;


use zbus::OwnedVariant;
use std::collections::HashMap;
use anyhow::{self, Ok};
use zbus::{Connection};


fn read_str<'a>(section: &'a HashMap<String, OwnedVariant>, key: &str) -> &'a str {
    section
        .get(key)
        .and_then(|v| v.downcast_ref::<&str>().ok())
        .unwrap_or("unknown")
}

pub async fn list_cn(conn: &Connection ) -> anyhow::Result<()>{
    let nm = SettingsProxy::new(conn).await?;
                let path = nm.list_connections().await?;
                
                for path in path {
                    let profile = ConnectionProxy::builder(conn)
                        .path(&path)
                        .build()
                        .await?;

                    let map = profile.get_settings().await?;
                    if let Some(section) = map.get("connection") {
                        let name = read_str(section, "id");
                        let conn_type = read_str(section, "type");
                        let uuid = read_str(section, "uuid");

                        println!("{name} | {conn_type} | {uuid}");
                    }
                }

    Ok(())
}