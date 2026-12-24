//! Schema migrations: forward-only steps that bring a stored document to [`SCHEMA_VERSION`].
//! Revisions keep the JSON they were written with; reading one upgrades it.
//!
//! To change the schema: raise [`SCHEMA_VERSION`], append a step to [`STEPS`] that rewrites the
//! JSON of the previous version, and add `fixtures/site/v<new>.json` to the tests' `FIXTURES`,
//! which upgrade the fixture of every version.

use serde_json::{Value, json};

use super::{SCHEMA_VERSION, SiteConfig};

mod v20;

/// Rewrites the JSON of one version into the next: `STEPS[0]` turns v1 into v2, and so on.
type Step = fn(&mut Value) -> Result<(), String>;

const STEPS: &[Step] = &[
    v1_to_v2,
    v2_to_v3,
    v3_to_v4,
    v4_to_v5,
    v5_to_v6,
    v6_to_v7,
    v7_to_v8,
    v8_to_v9,
    v9_to_v10,
    v10_to_v11,
    v11_to_v12,
    v12_to_v13,
    v13_to_v14,
    v14_to_v15,
    v15_to_v16,
    v16_to_v17,
    v17_to_v18,
    v18_to_v19,
    v20::v19_to_v20,
    v20::v20_to_v21,
    v20::v21_to_v22,
    v20::v22_to_v23,
    v20::v23_to_v24,
];

/// v2 (M4.1, D-075): the WAN's IPv6 becomes a mode (`ipv6: true` is DHCPv6 with delegation),
/// and it gains the ISP preset, a PCP and an MTU; DHCP gains its client options and PPPoE a
/// service name.
fn v1_to_v2(value: &mut Value) -> Result<(), String> {
    let wan = value
        .get_mut("wan")
        .and_then(Value::as_object_mut)
        .ok_or("the document has no WAN")?;
    let ipv6 = match wan.get("ipv6") {
        Some(Value::Bool(true)) => json!({ "mode": "dhcpv6", "reqprefix": null }),
        Some(Value::Bool(false)) => json!({ "mode": "off" }),
        _ => return Err("the WAN's ipv6 is not a boolean".to_owned()),
    };
    wan.insert("ipv6".to_owned(), ipv6);
    for field in ["pcp", "mtu", "preset"] {
        wan.insert(field.to_owned(), Value::Null);
    }
    let proto = wan
        .get_mut("proto")
        .and_then(Value::as_object_mut)
        .ok_or("the WAN has no proto")?;
    match proto.get("kind").and_then(Value::as_str) {
        Some("dhcp") => {
            for field in ["vendor_class", "client_id", "hostname"] {
                proto.insert(field.to_owned(), Value::Null);
            }
            proto.insert("send_options".to_owned(), json!([]));
        }
        Some("pppoe") => {
            proto.insert("service".to_owned(), Value::Null);
        }
        _ => {}
    }
    Ok(())
}

/// v3 (M4.1b, D-076): the WAN gains SQM and failover, both off, and every node that manages
/// `network` manages `sqm` and `mwan3` too (render writes them only on the gateway, only where
/// they are on or the node has them already).
fn v2_to_v3(value: &mut Value) -> Result<(), String> {
    let wan = value
        .get_mut("wan")
        .and_then(Value::as_object_mut)
        .ok_or("the document has no WAN")?;
    wan.insert("sqm".to_owned(), Value::Null);
    wan.insert("failover".to_owned(), Value::Null);
    let nodes = value
        .get_mut("nodes")
        .and_then(Value::as_array_mut)
        .ok_or("the document has no nodes")?;
    for node in nodes {
        let Some(managed) = node.get_mut("managed").and_then(Value::as_array_mut) else {
            return Err("a node has no managed packages".to_owned());
        };
        if managed.iter().any(|package| package == "network") {
            for package in ["sqm", "mwan3"] {
                if !managed.iter().any(|p| p == package) {
                    managed.push(json!(package));
                }
            }
        }
    }
    Ok(())
}

/// v4 (M4.2a, D-077): networks gain how clients get IPv6 (SLAAC with stateless DHCPv6, as
/// rendered before) and their pools DHCP options (none); nodes gain port profiles (none: every
/// port a trunk).
fn v3_to_v4(value: &mut Value) -> Result<(), String> {
    let networks = value
        .get_mut("networks")
        .and_then(Value::as_array_mut)
        .ok_or("the document has no networks")?;
    for network in networks {
        let network = network
            .as_object_mut()
            .ok_or("a network is not an object")?;
        network.insert("ipv6_clients".to_owned(), json!("slaac_stateless"));
        if let Some(dhcp) = network
            .get_mut("ipv4")
            .and_then(|ipv4| ipv4.get_mut("dhcp"))
            .and_then(Value::as_object_mut)
        {
            dhcp.insert(
                "options".to_owned(),
                json!({ "dns": [], "ntp": [], "domain": null, "boot": null, "custom": [] }),
            );
        }
    }
    let nodes = value
        .get_mut("nodes")
        .and_then(Value::as_array_mut)
        .ok_or("the document has no nodes")?;
    for node in nodes {
        let node = node.as_object_mut().ok_or("a node is not an object")?;
        node.insert("ports".to_owned(), json!([]));
    }
    Ok(())
}

/// v5 (M4.2b, D-079): the firewall gains port forwards and a DMZ host (none) and UPnP, off as
/// rendered before, for the default network when turned on; nodes that manage the firewall
/// manage `upnpd` too (render writes it only while UPnP is on or the node has it already).
fn v4_to_v5(value: &mut Value) -> Result<(), String> {
    let lan = value
        .get("networks")
        .and_then(Value::as_array)
        .and_then(|networks| {
            networks
                .iter()
                .find(|n| n.get("purpose").and_then(Value::as_str) == Some("default"))
        })
        .and_then(|n| n.get("id").cloned())
        .unwrap_or_else(|| json!("lan"));
    let firewall = value
        .get_mut("firewall")
        .and_then(Value::as_object_mut)
        .ok_or("the document has no firewall")?;
    firewall.insert("forwards".to_owned(), json!([]));
    firewall.insert("dmz".to_owned(), Value::Null);
    firewall.insert(
        "upnp".to_owned(),
        json!({ "enabled": false, "networks": [lan] }),
    );
    let nodes = value
        .get_mut("nodes")
        .and_then(Value::as_array_mut)
        .ok_or("the document has no nodes")?;
    for node in nodes {
        let Some(managed) = node.get_mut("managed").and_then(Value::as_array_mut) else {
            return Err("a node has no managed packages".to_owned());
        };
        if managed.iter().any(|p| p == "firewall") && !managed.iter().any(|p| p == "upnpd") {
            managed.push(json!("upnpd"));
        }
    }
    Ok(())
}

/// v6 (M5.1, D-083): WLANs gain a client limit and a schedule, both unset.
fn v5_to_v6(value: &mut Value) -> Result<(), String> {
    let wlans = value
        .get_mut("wlans")
        .and_then(Value::as_array_mut)
        .ok_or("the document has no WLANs")?;
    for wlan in wlans {
        let wlan = wlan.as_object_mut().ok_or("a WLAN is not an object")?;
        wlan.insert("max_clients".to_owned(), Value::Null);
        wlan.insert("schedule".to_owned(), Value::Null);
    }
    Ok(())
}

/// v7 (M5.2, D-085): WLANs gain roaming: 802.11r as the security mode suggests, 11k/v on.
fn v6_to_v7(value: &mut Value) -> Result<(), String> {
    let wlans = value
        .get_mut("wlans")
        .and_then(Value::as_array_mut)
        .ok_or("the document has no WLANs")?;
    for wlan in wlans {
        let wlan = wlan.as_object_mut().ok_or("a WLAN is not an object")?;
        wlan.insert("roaming".to_owned(), json!({ "fast": null, "hints": true }));
    }
    Ok(())
}

/// v8 (M5.2, D-090): steering, off; every WLAN takes part once it is on; nodes that manage
/// `wireless` manage `usteer` too (as `upnpd` came with `firewall`), so turning steering off
/// again stops it.
fn v7_to_v8(value: &mut Value) -> Result<(), String> {
    let site = value
        .as_object_mut()
        .ok_or("the document is not an object")?;
    site.insert("steering".to_owned(), json!({ "profile": "off" }));
    let wlans = value
        .get_mut("wlans")
        .and_then(Value::as_array_mut)
        .ok_or("the document has no WLANs")?;
    for wlan in wlans {
        let roaming = wlan
            .get_mut("roaming")
            .and_then(Value::as_object_mut)
            .ok_or("a WLAN has no roaming")?;
        roaming.insert("steer".to_owned(), json!(true));
    }
    let nodes = value
        .get_mut("nodes")
        .and_then(Value::as_array_mut)
        .ok_or("the document has no nodes")?;
    for node in nodes {
        let Some(managed) = node.get_mut("managed").and_then(Value::as_array_mut) else {
            return Err("a node has no managed packages".to_owned());
        };
        if managed.iter().any(|p| p == "wireless") && !managed.iter().any(|p| p == "usteer") {
            managed.push(json!("usteer"));
        }
    }
    Ok(())
}

/// v9 (M5.3, D-094): the mesh runs over the cables between nodes too, on VLAN 4094, and every
/// port profile lets it; the routing algorithm stays the one stored (D-095 changes new sites').
fn v8_to_v9(value: &mut Value) -> Result<(), String> {
    let mesh = value
        .get_mut("mesh")
        .and_then(Value::as_object_mut)
        .ok_or("the document has no mesh")?;
    mesh.insert("wired".to_owned(), json!(true));
    mesh.insert("wired_vlan".to_owned(), json!(4094));
    let nodes = value
        .get_mut("nodes")
        .and_then(Value::as_array_mut)
        .ok_or("the document has no nodes")?;
    for node in nodes {
        let ports = node
            .get_mut("ports")
            .and_then(Value::as_array_mut)
            .ok_or("a node has no ports")?;
        for port in ports {
            let port = port.as_object_mut().ok_or("a port is not an object")?;
            port.insert("backhaul".to_owned(), json!(true));
        }
    }
    Ok(())
}

/// v10 (M5.4, D-105): the gateway's adoption port, none.
fn v9_to_v10(value: &mut Value) -> Result<(), String> {
    value
        .as_object_mut()
        .ok_or("the document is not an object")?
        .insert("adoption_port".to_owned(), Value::Null);
    Ok(())
}

/// v11 (M6.1 b1a, D-112): the radios gain the RF plan the site follows, none yet.
fn v10_to_v11(value: &mut Value) -> Result<(), String> {
    value
        .get_mut("radio")
        .and_then(Value::as_object_mut)
        .ok_or("the document has no radio policy")?
        .insert("plan".to_owned(), json!({ "radios": [], "mesh": null }));
    Ok(())
}

/// v12 (M8.1a1, D-132): services gain the upstream DNS (the ISP's, as rendered before), DDNS
/// (none) and the NTP server (on, as before); nodes that manage `dhcp` manage `https-dns-proxy`
/// and `ddns` too (render writes them only on the gateway, while in use or held).
fn v11_to_v12(value: &mut Value) -> Result<(), String> {
    let services = value
        .get_mut("services")
        .and_then(Value::as_object_mut)
        .ok_or("the document has no services")?;
    services.insert("upstream".to_owned(), json!({ "kind": "isp" }));
    services.insert("ddns".to_owned(), json!([]));
    services.insert("ntp_server".to_owned(), json!(true));
    let nodes = value
        .get_mut("nodes")
        .and_then(Value::as_array_mut)
        .ok_or("the document has no nodes")?;
    for node in nodes {
        let Some(managed) = node.get_mut("managed").and_then(Value::as_array_mut) else {
            return Err("a node has no managed packages".to_owned());
        };
        if managed.iter().any(|p| p == "dhcp") {
            for package in ["https_dns_proxy", "ddns"] {
                if !managed.iter().any(|p| p == package) {
                    managed.push(json!(package));
                }
            }
        }
    }
    Ok(())
}

/// v13 (M8.1a2, D-133): services gain DNS filtering, off, with the default lists preselected.
fn v12_to_v13(value: &mut Value) -> Result<(), String> {
    let blocking = serde_json::to_value(super::blocking::Blocking::default())
        .map_err(|err| err.to_string())?;
    value
        .get_mut("services")
        .and_then(Value::as_object_mut)
        .ok_or("the document has no services")?
        .insert("blocking".to_owned(), blocking);
    Ok(())
}

/// v14 (M8.1a2a2, D-133): DNS filtering gains query statistics, on while filtering is.
fn v13_to_v14(value: &mut Value) -> Result<(), String> {
    value
        .pointer_mut("/services/blocking")
        .and_then(Value::as_object_mut)
        .ok_or("the document has no DNS filtering")?
        .entry("stats")
        .or_insert(json!(true));
    Ok(())
}

/// v15 (M8.1b1, D-136): WLANs gain multicast to unicast (on, OpenWrt's default); nodes that
/// manage `dhcp` manage `mdns_repeater` too (render writes it only on the gateway, while two
/// networks or more reflect mDNS, or the node holds it).
fn v14_to_v15(value: &mut Value) -> Result<(), String> {
    let wlans = value
        .get_mut("wlans")
        .and_then(Value::as_array_mut)
        .ok_or("the document has no WLANs")?;
    for wlan in wlans {
        wlan.as_object_mut()
            .ok_or("a WLAN is not an object")?
            .insert("multicast_to_unicast".to_owned(), json!(true));
    }
    let nodes = value
        .get_mut("nodes")
        .and_then(Value::as_array_mut)
        .ok_or("the document has no nodes")?;
    for node in nodes {
        let Some(managed) = node.get_mut("managed").and_then(Value::as_array_mut) else {
            return Err("a node has no managed packages".to_owned());
        };
        if managed.iter().any(|p| p == "dhcp") && !managed.iter().any(|p| p == "mdns_repeater") {
            managed.push(json!("mdns_repeater"));
        }
    }
    Ok(())
}

/// v16 (M8.1b2b, D-138): the site gains its schedules (restarts and LEDs, both off), and each
/// node follows them.
fn v15_to_v16(value: &mut Value) -> Result<(), String> {
    value
        .as_object_mut()
        .ok_or("the document is not an object")?
        .insert(
            "schedules".to_owned(),
            json!({ "reboot": null, "leds_off": null }),
        );
    let nodes = value
        .get_mut("nodes")
        .and_then(Value::as_array_mut)
        .ok_or("the document has no nodes")?;
    for node in nodes {
        let node = node.as_object_mut().ok_or("a node is not an object")?;
        node.insert("reboot".to_owned(), json!({ "kind": "site" }));
        node.insert("led_schedule".to_owned(), json!(true));
    }
    Ok(())
}

/// v17 (M8.2a1a, D-140): the site gains its VPN (no WireGuard server), and `wireguard` leaves
/// the managed packages (never renderable: WireGuard rides on `network` and `firewall`).
fn v16_to_v17(value: &mut Value) -> Result<(), String> {
    value
        .as_object_mut()
        .ok_or("the document is not an object")?
        .insert("vpn".to_owned(), json!({ "wireguard": null }));
    let nodes = value
        .get_mut("nodes")
        .and_then(Value::as_array_mut)
        .ok_or("the document has no nodes")?;
    for node in nodes {
        let Some(managed) = node.get_mut("managed").and_then(Value::as_array_mut) else {
            return Err("a node has no managed packages".to_owned());
        };
        managed.retain(|p| p != "wireguard");
    }
    Ok(())
}

/// v18 (M8.2a2a, D-140): the VPN gains the gateway's Tailscale (none).
fn v17_to_v18(value: &mut Value) -> Result<(), String> {
    value
        .get_mut("vpn")
        .and_then(Value::as_object_mut)
        .ok_or("the document has no VPN")?
        .insert("tailscale".to_owned(), Value::Null);
    Ok(())
}

/// v19 (M8.3a4a, D-143): a raw section may unset options, remove its section and find an
/// anonymous one by the options it holds (none of them).
fn v18_to_v19(value: &mut Value) -> Result<(), String> {
    let Some(nodes) = value.get_mut("nodes").and_then(Value::as_array_mut) else {
        return Err("the document has no nodes".to_owned());
    };
    for node in nodes {
        let Some(raw) = node.get_mut("raw").and_then(Value::as_array_mut) else {
            return Err("a node has no raw sections".to_owned());
        };
        for section in raw.iter_mut().filter_map(Value::as_object_mut) {
            section.insert("unset".to_owned(), json!([]));
            section.insert("remove".to_owned(), Value::Bool(false));
            section.insert("matching".to_owned(), json!({}));
        }
    }
    Ok(())
}

const _: () = assert!(STEPS.len() + 1 == SCHEMA_VERSION as usize);

/// Why a stored document cannot be read.
#[derive(Debug, thiserror::Error)]
pub enum SchemaError {
    #[error("the document has no schema version")]
    Missing,
    #[error("the document's schema {found} is newer than this uniwrt knows ({SCHEMA_VERSION})")]
    TooNew { found: u64 },
    #[error("upgrading the document from schema {from} failed: {reason}")]
    Step { from: u64, reason: String },
    #[error("the document does not match schema {SCHEMA_VERSION}")]
    Invalid(#[source] serde_json::Error),
}

/// The document `value`, upgraded to the current schema.
pub fn upgrade(mut value: Value) -> Result<SiteConfig, SchemaError> {
    let found = value
        .get("schema")
        .and_then(Value::as_u64)
        .filter(|&found| found >= 1)
        .ok_or(SchemaError::Missing)?;
    if found > u64::from(SCHEMA_VERSION) {
        return Err(SchemaError::TooNew { found });
    }
    for (from, step) in (found..).zip(STEPS.iter().skip(usize::try_from(found - 1).unwrap_or(0))) {
        step(&mut value).map_err(|reason| SchemaError::Step { from, reason })?;
        if let Some(schema) = value.get_mut("schema") {
            *schema = (from + 1).into();
        }
    }
    serde_json::from_value(value).map_err(SchemaError::Invalid)
}
