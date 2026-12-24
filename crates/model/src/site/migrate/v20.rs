//! The schema steps from v20 on, kept apart so the module stays small.

use serde_json::{Map, Value, json};

/// v20 (M9.0b1, D-146): the upstream DNS becomes ordered layers (encrypted resolvers, plain
/// servers, the ISP's) with a strict switch: the ISP's stays the ISP's alone, custom servers stay
/// alone (the ISP's off), and DoH stays strict (DoH alone, as dnsmasq asked it before) with each
/// resolver tagged `doh`; nodes that manage `dhcp` manage `stubby` too (render writes it only
/// on the gateway, while DoT is in use or the package is held).
pub(super) fn v19_to_v20(value: &mut Value) -> Result<(), String> {
    let services = value
        .get_mut("services")
        .and_then(Value::as_object_mut)
        .ok_or("the document has no services")?;
    let old = services
        .get("upstream")
        .and_then(Value::as_object)
        .ok_or("the services have no upstream")?;
    let list = |key: &str| -> Result<Vec<Value>, String> {
        old.get(key)
            .and_then(Value::as_array)
            .cloned()
            .ok_or_else(|| format!("the upstream has no {key}"))
    };
    let upstream = match old.get("kind").and_then(Value::as_str) {
        Some("isp") => json!({ "encrypted": [], "servers": [], "isp": true, "strict": false }),
        Some("custom") => {
            json!({ "encrypted": [], "servers": list("servers")?, "isp": false, "strict": false })
        }
        Some("doh") => {
            let mut encrypted = Vec::new();
            for resolver in list("resolvers")? {
                let Value::Object(fields) = resolver else {
                    return Err("a DoH resolver is not an object".to_owned());
                };
                let mut tagged = Map::from_iter([("protocol".to_owned(), json!("doh"))]);
                tagged.extend(fields);
                encrypted.push(Value::Object(tagged));
            }
            json!({ "encrypted": encrypted, "servers": [], "isp": false, "strict": true })
        }
        _ => return Err("the upstream's kind is unknown".to_owned()),
    };
    services.insert("upstream".to_owned(), upstream);
    let nodes = value
        .get_mut("nodes")
        .and_then(Value::as_array_mut)
        .ok_or("the document has no nodes")?;
    for node in nodes {
        let Some(managed) = node.get_mut("managed").and_then(Value::as_array_mut) else {
            return Err("a node has no managed packages".to_owned());
        };
        if managed.iter().any(|p| p == "dhcp") && !managed.iter().any(|p| p == "stubby") {
            managed.push(json!("stubby"));
        }
    }
    Ok(())
}

/// v24: a backup line at the gateway gains how it is used, a backup as before.
pub(super) fn v23_to_v24(value: &mut Value) -> Result<(), String> {
    let failover = value
        .get_mut("wan")
        .and_then(|wan| wan.get_mut("failover"))
        .ok_or("the WAN has no failover")?;
    if let Some(failover) = failover.as_object_mut() {
        failover.insert("share".to_owned(), json!({ "mode": "backup" }));
    }
    Ok(())
}

/// v23 (M11.1a, D-169): the WAN gains lines at access points (none) and their transit.
pub(super) fn v22_to_v23(value: &mut Value) -> Result<(), String> {
    let wan = value
        .get_mut("wan")
        .and_then(Value::as_object_mut)
        .ok_or("the document has no WAN")?;
    wan.insert("lines".to_owned(), json!([]));
    wan.insert("transit".to_owned(), json!("172.31.255.0/24"));
    Ok(())
}

/// v22 (M9.6b, D-157): WLANs gain per-band security overrides, none.
pub(super) fn v21_to_v22(value: &mut Value) -> Result<(), String> {
    let wlans = value
        .get_mut("wlans")
        .and_then(Value::as_array_mut)
        .ok_or("the document has no WLANs")?;
    for wlan in wlans {
        wlan.as_object_mut()
            .ok_or("a WLAN is not an object")?
            .insert("band_security".to_owned(), json!({}));
    }
    Ok(())
}

/// v21 (M9.3a2b2, D-150): nodes gain SSH hardening, off; none manages `dropbear` yet (render
/// writes it only for nodes that opt in).
pub(super) fn v20_to_v21(value: &mut Value) -> Result<(), String> {
    let nodes = value
        .get_mut("nodes")
        .and_then(Value::as_array_mut)
        .ok_or("the document has no nodes")?;
    for node in nodes {
        node.as_object_mut()
            .ok_or("a node is not an object")?
            .insert(
                "ssh".to_owned(),
                json!({ "key_only": false, "management_only": false }),
            );
    }
    Ok(())
}
