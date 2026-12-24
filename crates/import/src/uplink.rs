//! SQM and failover, from the gateway (features/wan.md, SQM and Failover; D-076): the first
//! queue of `sqm` that is on and shapes with cake, and a backup line `wanb` in `network` that
//! mwan3 checks. A queue under another name is renamed `wan`, as render names it; queues that
//! are off stay as they are. The weekly autotune isn't in UCI: it stays as `base` had it.

use std::{collections::BTreeMap, net::IpAddr};

use uniwrt_model::site::{
    SiteConfig,
    gateway::{BackupLink, BackupProto, Failover, LineShare, Sqm},
};

use uniwrt_uci::{Package, Section};

use crate::{Source, read};

/// The name render gives the queue.
const QUEUE: &str = "wan";
const WANB: &str = "wanb";

pub(crate) fn import(
    site: &mut SiteConfig,
    base: &SiteConfig,
    gateway: &Source<'_>,
    renames: &mut read::Renames,
) {
    site.wan.sqm = sqm(base, gateway, renames);
    site.wan.failover = failover(gateway);
}

fn sqm(base: &SiteConfig, gateway: &Source<'_>, renames: &mut read::Renames) -> Option<Sqm> {
    let queue = read::sections(gateway.packages, "sqm", "queue").find(|q| {
        q.option("enabled") == Some("1")
            && q.option("qdisc").is_none_or(|qdisc| qdisc == "cake")
            && q.option("interface").is_some()
    })?;
    let rate = |name: &str| queue.option(name)?.parse::<u32>().ok().filter(|&r| r > 0);
    let sqm = Sqm {
        download_kbps: rate("download")?,
        upload_kbps: rate("upload")?,
        overhead: match queue.option("linklayer") {
            Some("ethernet" | "atm") => queue.option("overhead").and_then(|o| o.parse().ok()),
            _ => None,
        },
        autotune: base.wan.sqm.as_ref().is_some_and(|sqm| sqm.autotune),
    };
    if let Some(name) = queue.name.as_deref().filter(|name| *name != QUEUE) {
        renames.queues.insert(name.to_owned(), QUEUE.to_owned());
    }
    Some(sqm)
}

fn failover(gateway: &Source<'_>) -> Option<Failover> {
    let network = gateway.packages.get("network")?;
    let wanb = network.section(WANB).filter(|s| s.kind == "interface")?;
    let tracked = read::sections(gateway.packages, "mwan3", "interface")
        .any(|s| s.name.as_deref() == Some(WANB) && s.option("enabled") != Some("0"));
    if !tracked {
        return None;
    }
    let link = link(network, wanb.option("device")?)?;
    Some(Failover {
        link,
        proto: proto(wanb)?,
        share: share(gateway.packages),
    })
}

/// The rendered members share the traffic by weight when their metrics match. mwan3's stock
/// configuration has members of its own in every combination, whether a rule uses them or not,
/// so those say nothing.
fn share(packages: &BTreeMap<String, Package>) -> LineShare {
    let member = |name: &str| {
        let section = packages.get("mwan3")?.section(name)?;
        let number = |option| section.option(option)?.parse::<u8>().ok();
        Some((number("metric")?, number("weight")?))
    };
    match (member("wan_m1"), member("wanb_m2")) {
        (Some((a, wan)), Some((b, line))) if a == b => LineShare::Balance { wan, line },
        _ => LineShare::Backup,
    }
}

/// The port (on a VLAN when an 802.1Q device of that name is declared) or USB tether that
/// `device` names: a backup line's, here or at an access point.
pub(crate) fn link(network: &Package, device: &str) -> Option<BackupLink> {
    let declared = network
        .sections_of("device")
        .find(|d| d.option("name") == Some(device) && d.option("type") == Some("8021q"));
    Some(match declared {
        Some(vlan) => BackupLink::Port {
            port: vlan.option("ifname")?.to_owned(),
            vlan: vlan.option("vid")?.parse().ok(),
        },
        None if device.starts_with("usb") => BackupLink::Usb {
            device: device.to_owned(),
        },
        None => BackupLink::Port {
            port: device.to_owned(),
            vlan: None,
        },
    })
}

/// How a backup line's interface gets its address: DHCP, or static with its gateway.
pub(crate) fn proto(interface: &Section) -> Option<BackupProto> {
    Some(match interface.option("proto")? {
        "dhcp" => BackupProto::Dhcp,
        "static" => BackupProto::Static {
            address: read::ipv4(interface)?,
            gateway: interface.option("gateway")?.parse().ok()?,
            dns: read::items(interface, "dns")
                .into_iter()
                .filter_map(|d| d.parse::<IpAddr>().ok())
                .collect(),
        },
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use uniwrt_model::site::gateway::LineShare;
    use uniwrt_uci::{Package, Section};

    use super::share;

    #[test]
    fn stock_members_do_not_read_as_balanced() {
        let member = |name, interface, metric, weight| {
            Section::named("member", name)
                .with("interface", interface)
                .with("metric", metric)
                .with("weight", weight)
        };
        let mut package = Package::new("mwan3");
        package.sections = vec![
            member("wan_m1_w3", "wan", "1", "3"),
            member("wanb_m1_w2", "wanb", "1", "2"),
        ];
        let read =
            |package: &Package| share(&BTreeMap::from([("mwan3".to_owned(), package.clone())]));
        assert_eq!(read(&package), LineShare::Backup);
        package.sections.extend([
            member("wan_m1", "wan", "1", "3"),
            member("wanb_m2", "wanb", "1", "2"),
        ]);
        assert_eq!(read(&package), LineShare::Balance { wan: 3, line: 2 });
    }
}
