use zbus::{Connection, OwnedVariant, Variant};
use anyhow;
use std::collections::HashMap;
use std::net::Ipv4Addr;
use crate::nm::active::ActiveConnectionProxy;
use crate::nm::devices::DeviceProxy;
use crate::nm::manager::NetworkManagerProxy;
use crate::nm::settings::SettingsMap;
use crate::nm::NmSettingsUpdate2Flags;
use crate::nm::{ manager::DnsManagerProxy, settings::{ConnectionProxy, SettingsProxy}};


fn read_str<'a>(section: &'a HashMap<String, OwnedVariant>, key: &str) -> &'a str {
    section
        .get(key)
        .and_then(|v| v.downcast_ref::<&str>().ok())
        .unwrap_or("unknown")
}
fn read_str_list(section: &HashMap<String, OwnedVariant>, key: &str) -> Vec<String> {
section
        .get(key)
        .and_then(|v| Vec::<String>::try_from(v.clone()).ok())
        .unwrap_or_default()
}

fn to_borrowed(map: &SettingsMap) -> HashMap<&str , HashMap<&str, &Variant<'_> >> {
    map.iter()
        .map(|(section, key)|{
            let inner = key.iter().map(|(k,v)| (k.as_str(), &**v)).collect();
            (section.as_str(), inner)
        })
        .collect()
}

async fn reapply_if_active(conn: &Connection, uuid: &str) -> anyhow::Result<()> {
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

fn parse_dns_input(input:&str) -> anyhow::Result<Vec<String>> {
    let raw: Vec<&str> = match input.trim().to_lowercase().as_str() {
        "cloudflare" | "cf" => vec!["1.1.1.1", "1.0.0.1"],
        "google" => vec!["8.8.8.8", "8.8.4.4"],
        "quad9" => vec!["9.9.9.9", "149.112.112.112"],
        "adguard" => vec!["94.140.14.14", "94.140.15.15"],
        _=> input
        .split(|c:char| c == ',' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .collect()
    };
    if raw.is_empty() {
        anyhow::bail!("Provide at least one IPv4 address or preset (cloudflare, google, quad9, adguard).");
    }

    let mut validate = Vec::new();
    for s in raw {
        let ip : Ipv4Addr = s
            .parse()
            .map_err(|_| anyhow::anyhow!("Invalid IPv4 address: '{s}'"))?;
        validate.push(ip.to_string());
    }
    Ok(validate)
}

pub async fn dns_status(conn: &Connection) -> anyhow::Result<()> {

    let dns = DnsManagerProxy::new(conn).await?;
    let mode = dns.mode().await?;
    let manager = dns.rc_manager().await?;
    let config = dns.configuration().await?;
    println!("MODE: {mode} MANAGER: {manager}");

    if config.is_empty() {
        anyhow::bail!("No active DNS configration");
    }
   
   for config_path in config {
        let interface = read_str(&config_path, "interface");
        let nameserver = read_str_list(&config_path, "nameservers");
        let domains = read_str_list(&config_path, "domains");
        println!("Interface {interface} | Nameserver: {} | Domains: {}", 
            if nameserver.is_empty() {"--".to_string()} else {nameserver.join(", ")},
            if domains.is_empty() {"--".to_string()} else {domains.join(", ")}
        );
   }

    Ok(())
}

pub async fn dns_set(conn: &Connection, uuid: &str, server: &str) -> anyhow::Result<()> {
    let stt = SettingsProxy::new(conn).await?;
    let con_path = stt.get_connection_by_uuid(uuid).await?;
    let con = ConnectionProxy::builder(conn).path(&con_path).build().await?;

    let servers = parse_dns_input(server)?;
    let mut map = con.get_settings().await?;
    let mut dns_u32 = Vec::new();
    for s in &servers {
        let ip: Ipv4Addr = s.parse()?;
        dns_u32.push(u32::from_ne_bytes(ip.octets()));
    }
    let ipv4 = map.entry("ipv4".into()).or_default();
    ipv4.remove("dns-data");
    ipv4.insert("dns".into(), Variant::from(dns_u32).try_into_owned()?);
    ipv4.insert("ignore-auto-dns".into(), Variant::from(true).try_into_owned()?);

    let flags = NmSettingsUpdate2Flags::TO_DISK.bits();
    con.update2(to_borrowed(&map), flags, HashMap::new()).await?;

        reapply_if_active(conn, uuid).await?;
        println!("DNS update for {uuid} -> {}", servers.join(", "));
    Ok(())
}

pub async fn dns_reset(conn: &Connection, uuid: &str) ->anyhow::Result<()> {
    let stt = SettingsProxy::new(conn).await?;
    let con_path = stt.get_connection_by_uuid(uuid).await?;
    let con = ConnectionProxy::builder(conn).path(&con_path).build().await?;

    let mut map = con.get_settings().await?;

    if let Some(ipv4) = map.get_mut("ipv4") {
        ipv4.remove("dns");
        ipv4.remove("dns-data");
        ipv4.insert("ignore-auto-dns".into(), Variant::from(false).try_into_owned()?);
    }

    let flags = NmSettingsUpdate2Flags::TO_DISK.bits();
    con.update2(to_borrowed(&map), flags, HashMap::new()).await?;
    reapply_if_active(conn, uuid).await?;
    println!("DNS rest to automatic (DHCP) for {uuid}");
    Ok(())
}

pub async fn dns_global(conn: &Connection, server: Option<&str>) -> anyhow::Result<()> {
    let nm = NetworkManagerProxy::new(conn).await?;
    
    match server {
        Some("clear") | Some("reset") |Some("off") => {
            nm.set_global_dns_configuration(HashMap::new()).await?;
        }
        Some(input) => {
            let servers = parse_dns_input(input)?;

            let mut default_domain: HashMap<&str, Variant<'_>> = HashMap::new();
            default_domain.insert("servers", Variant::from(servers.clone()));

            let mut domains: HashMap<&str, HashMap<&str, Variant<'_>>> = HashMap::new();
            domains.insert("*", default_domain);

            let mut config: HashMap<&str, Variant<'_>> = HashMap::new();
            config.insert("domains", Variant::from(domains));

            nm.set_global_dns_configuration(config).await?;
            println!("Global DNS set to {}", servers.join(", "));
        }
        None => {
            let gnds = nm.global_dns_configuration().await?;
            if gnds.is_empty() {
                println!("Global DNS: not configured (using per-connection DNS)");
            }
            let searches = read_str_list(&gnds, "searches");
            if searches.is_empty() {
                println!("Search domain {}", searches.join(", "));
            }
            if let Some(domains_val) = gnds.get("domains") 
                && let  Ok(domains) = HashMap::<String, HashMap<String, OwnedVariant>>::try_from(domains_val.clone()) {
                    for (domain, settings) in domains {
                        let servers = read_str_list(&settings, "servers");
                        println!("Domain '{domain}' -> {}", servers.join(", "));
                    }
                }
        }
    }
    

    Ok(())
}

pub async fn dns_flush(conn: &Connection, full: bool) -> anyhow::Result<()> {
    let nm = NetworkManagerProxy::new(conn).await?;
    let flag = if full {0x4} else {0x2};
    nm.reload(flag).await?;
    println!("DNS reloaded ({})", if full {"dns-full"} else {"dns-rc"});
    Ok(())
}