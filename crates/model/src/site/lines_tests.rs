//! Backup lines at access points (D-169): their validation, transit addresses, secret slots,
//! migration, and what removing or replacing their AP does to them.

use std::{collections::BTreeSet, net::Ipv4Addr};

use uniwrt_core::{MacAddr, NodeId};

use super::{
    SecretRef, SiteConfig,
    gateway::{BackupProto, WanProto},
    ipam,
    lines::{ApLine, TRANSIT, Uplink, UplinkSecurity},
    network::Purpose,
    remove::remove_node,
    replace::{Device, replace_node},
    validate::{Severity, validate},
};
use crate::wifi::Band;

fn fixture() -> SiteConfig {
    let json = include_str!("../../fixtures/site/v24.json");
    super::migrate::upgrade(serde_json::from_str(json).unwrap()).unwrap()
}

fn issues_after(edit: impl FnOnce(&mut SiteConfig)) -> Vec<(String, Severity)> {
    let mut config = fixture();
    edit(&mut config);
    let nodes: BTreeSet<NodeId> = [NodeId::new(1), NodeId::new(2)].into();
    validate(&config, &nodes)
        .into_iter()
        .filter(|issue| issue.path.starts_with("wan/lines") || issue.path == "wan/transit")
        .map(|issue| (issue.path, issue.severity))
        .collect()
}

fn error(path: &str) -> Vec<(String, Severity)> {
    vec![(path.to_owned(), Severity::Error)]
}

fn port_line(id: u8, node: i64, vlan: u16) -> ApLine {
    ApLine {
        id,
        node: NodeId::new(node),
        vlan,
        uplink: Uplink::Port {
            port: "lan4".to_owned(),
            vlan: None,
        },
        proto: BackupProto::Dhcp,
    }
}

#[test]
fn the_fixture_s_line_validates_and_older_documents_have_none() {
    let config = fixture();
    assert_eq!(config.wan.lines.len(), 1);
    assert_eq!(config.wan.transit, TRANSIT);
    assert_eq!(issues_after(|_| {}), []);
    let v22 = include_str!("../../fixtures/site/v22.json");
    let old = super::migrate::upgrade(serde_json::from_str(v22).unwrap()).unwrap();
    assert_eq!(old.wan.lines, []);
    assert_eq!(old.wan.transit, TRANSIT);
}

#[test]
fn each_line_takes_its_own_slash_30_of_the_transit() {
    let line = port_line(1, 2, 4093);
    assert_eq!(
        line.addresses(TRANSIT),
        Some((
            Ipv4Addr::new(172, 31, 255, 5),
            Ipv4Addr::new(172, 31, 255, 6)
        ))
    );
    assert_eq!(
        line.subnet(TRANSIT),
        Some("172.31.255.4/30".parse().unwrap())
    );
    assert_eq!(
        port_line(63, 2, 4093).addresses(TRANSIT).map(|a| a.1),
        Some(Ipv4Addr::new(172, 31, 255, 254))
    );
    assert_eq!(port_line(64, 2, 4093).addresses(TRANSIT), None);
    assert_eq!(port_line(0, 2, 4093).addresses(TRANSIT), None);
    assert_eq!(line.interface(), "wanl1");
}

#[test]
fn a_line_needs_an_adopted_ap_of_its_own_and_a_free_vlan() {
    assert_eq!(
        issues_after(|c| c.wan.lines[0].node = NodeId::new(9)),
        error("wan/lines/1/node")
    );
    assert_eq!(
        issues_after(|c| c.wan.lines.push(port_line(2, 2, 4092))),
        error("wan/lines/2/node")
    );
    assert_eq!(
        issues_after(|c| c.wan.lines.push(port_line(1, 1, 4092))),
        error("wan/lines/1")
    );
    assert_eq!(
        issues_after(|c| c.wan.lines[0].vlan = c.mesh.wired_vlan),
        error("wan/lines/1/vlan")
    );
    let network = issues_after(|c| {
        let vid = c.networks.iter().find_map(|n| n.vlan).unwrap_or(1);
        c.wan.lines[0].vlan = vid;
    });
    assert_eq!(network, error("wan/lines/1/vlan"));
    assert_eq!(
        issues_after(|c| c.wan.lines.push(port_line(2, 1, 4093))),
        error("wan/lines/2/vlan")
    );
    assert_eq!(
        issues_after(|c| c.wan.lines[0].id = 64),
        error("wan/lines/64")
    );
}

#[test]
fn a_wifi_line_needs_its_passphrase_unless_open() {
    let set = |security, passphrase: Option<SecretRef>| {
        move |c: &mut SiteConfig| {
            if let Uplink::Wifi {
                security: s,
                passphrase: p,
                ..
            } = &mut c.wan.lines[0].uplink
            {
                *s = security;
                *p = passphrase;
            }
        }
    };
    assert_eq!(
        issues_after(set(UplinkSecurity::Wpa2, None)),
        error("wan/lines/1/passphrase")
    );
    assert_eq!(issues_after(set(UplinkSecurity::Open, None)), []);
    let sixty = issues_after(|c| {
        if let Uplink::Wifi { band, .. } = &mut c.wan.lines[0].uplink {
            *band = Band::G60;
        }
    });
    assert_eq!(sixty, error("wan/lines/1/uplink/band"));
}

#[test]
fn the_transit_stays_private_and_clear_of_the_site_s_subnets() {
    let lan = fixture().networks[0].ipv4.as_ref().unwrap().address.trunc();
    assert_eq!(issues_after(|c| c.wan.transit = lan), error("wan/transit"));
    assert_eq!(
        issues_after(|c| c.wan.transit = "8.8.8.0/24".parse().unwrap()),
        error("wan/transit")
    );
    // Too small for line 1's /30.
    let small = issues_after(|c| c.wan.transit = "172.31.255.0/30".parse().unwrap());
    assert_eq!(small, error("wan/lines/1"));
    let v6only = issues_after(|c| c.wan.proto = WanProto::None);
    assert!(v6only.contains(&("wan/lines".to_owned(), Severity::Error)));
}

#[test]
fn the_passphrase_is_a_secret_slot() {
    let mut config = fixture();
    let path = "wan/lines/1/passphrase";
    assert!(
        config
            .secrets()
            .iter()
            .any(|slot| slot.path == path && slot.value.is_some())
    );
    let other = SecretRef::new("config/0000000000000000000000000000beef").unwrap();
    let held = config.secret(path).cloned().unwrap();
    config.replace_secret(&held, &other);
    assert_eq!(config.secret(path), Some(&other));
    assert!(config.set_secret(path, None));
    assert_eq!(config.secret(path), None);
    assert!(super::secrets::check_secret(path, &"a".repeat(64)).is_ok());
}

#[test]
fn ipam_never_suggests_a_line_s_vlan() {
    let mut config = fixture();
    config.networks.retain(|n| n.vlan.is_none());
    config.wan.lines[0].vlan = 30;
    assert_eq!(ipam::free_vlan(&config, Purpose::Iot), Some(31));
}

#[test]
fn removing_the_ap_removes_its_line() {
    let mut config = fixture();
    let node = config.wan.lines[0].node;
    assert!(remove_node(&mut config, node, &[]));
    assert_eq!(config.wan.lines, []);
}

#[test]
fn a_replacement_keeps_a_line_whose_band_or_port_it_has() {
    let mac = |last| MacAddr::new([2, 0, 0, 0, 0, last]);
    let device = |last, radios: &[(&str, Band)], ports: &[&str]| Device {
        mac: mac(last),
        radios: radios.iter().map(|(r, b)| ((*r).to_owned(), *b)).collect(),
        ports: ports.iter().map(|p| (*p).to_owned()).collect(),
    };
    let old = device(
        1,
        &[("radio0", Band::G2), ("radio1", Band::G5)],
        &["lan1", "lan4"],
    );
    let mut config = fixture();
    let node = config.wan.lines[0].node;
    let same = device(2, &[("radio0", Band::G2)], &["lan1"]);
    let kept = replace_node(&mut config, node, &old, &same);
    assert_eq!(kept.dropped.lines, Vec::<String>::new());
    assert_eq!(config.wan.lines.len(), 1);
    let no_2g = device(3, &[("radio0", Band::G5)], &["lan1"]);
    let replaced = replace_node(&mut config, node, &old, &no_2g);
    assert_eq!(replaced.dropped.lines, ["wanl1"]);
    assert!(replaced.changed && config.wan.lines.is_empty());

    let mut config = fixture();
    config.wan.lines[0] = port_line(1, node.get(), 4093);
    let replaced = replace_node(&mut config, node, &old, &no_2g);
    assert_eq!(replaced.dropped.lines, ["wanl1"]);
}
