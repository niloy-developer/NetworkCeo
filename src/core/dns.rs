use zbus::{Connection, OwnedVariant};
use anyhow;
use std::collections::HashMap;
use crate::nm::manager::DnsManagerProxy;


fn read_str<'a>(section: &'a HashMap<String, OwnedVariant>, key: &str) -> &'a str {
    section
        .get(key)
        .and_then(|v| v.downcast_ref::<&str>().ok())
        .unwrap_or("unknown")
}


pub async fn dns_status(conn: &Connection) -> anyhow::Result<()> {

    let dns = DnsManagerProxy::new(conn).await?;
    let mode = dns.mode().await?;
    let manager = dns.rc_manager().await?;
    let config = dns.configuration().await?;
    println!("MODE: {mode} MANAGER: {manager}");
   
   for config_path in config {
        let interface = read_str(&config_path, "interface");
        let nameserver = read_str(&config_path, "nameservers");
        println!("Interface {interface} | Nameserver: {nameserver}");
   }

    Ok(())
}