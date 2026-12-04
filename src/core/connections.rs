use crate::nm::settings::{SettingsProxy, ConnectionProxy};
use crate::nm::active::ActiveConnectionProxy;
use crate::nm::manager::NetworkManagerProxy;


use zbus::OwnedVariant;
use std::collections::HashMap;
use anyhow::{self, Ok};
use zbus::{Connection, ObjectPath};


fn read_str<'a>(section: &'a HashMap<String, OwnedVariant>, key: &str) -> &'a str {
    section
        .get(key)
        .and_then(|v| v.downcast_ref::<&str>().ok())
        .unwrap_or("unknown")
}

pub async fn list_cn(conn: &Connection, active: bool) -> anyhow::Result<()>{
 
    if !active {
            let stt = SettingsProxy::new(conn).await?;
            let data = stt.list_connections().await?;
           
                for path in data {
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
    } else {
        let nm = NetworkManagerProxy::new(conn).await?;
        let path = nm.active_connections().await?;
         for path in path {
            let profile = ActiveConnectionProxy::builder(conn)
                .path(&path)
                .build()
                .await?;

            let id = profile.id().await?;
            let uuid = profile.uuid().await?;
            let type_ = profile.type_().await?;
            println!("Id {id} | UUID {uuid} | TYPE {type_}");
         }
    }
    

    Ok(())
}

pub async fn on_cn (conn: &Connection, id: &str) -> anyhow::Result<()> {

    let stt = SettingsProxy::new(conn).await?;
    let nm = NetworkManagerProxy::new(conn).await?;
    
    let con_data = stt.get_connection_by_uuid(id).await?;
    let any = ObjectPath::try_from("/")?;

    let data = nm.activate_connection(&con_data, &any, &any).await?;
    dbg!(data);

    Ok(())

}

pub async fn off_cn (conn: &Connection, id: &str) -> anyhow::Result<()> {

    let nm = NetworkManagerProxy::new(conn).await?;

    for path in nm.active_connections().await? {

        let ac = ActiveConnectionProxy::builder(conn)
            .path(&path)
            .build()
            .await?;

        let uuid = ac.uuid().await?;

        if uuid == id {
            nm.deactivate_connection(&path).await?;
            
        }
    }

    Ok(())
}


pub async fn delete_cn (conn: &Connection, id: &str) -> anyhow::Result<()> {

    let stt = SettingsProxy::new(conn).await?;
    let uuid_path = stt.get_connection_by_uuid(id).await?;
    let con = ConnectionProxy::builder(conn)
        .path(&uuid_path)
        .build()
        .await?;
    con.delete().await?;

    Ok(())
}