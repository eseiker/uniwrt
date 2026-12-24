//! Backup lines at access points (D-169): the gateway's `wanl<id>` and mwan3, the line's AP
//! (transit, uplink, routing table, firewall, Wi-Fi client), and the VLAN every other node
//! carries.

// Tests and their fixtures may panic on what they set up.
#![allow(clippy::unwrap_used)]

mod support;

use insta::assert_snapshot;
use uniwrt_core::NodeId;
use uniwrt_model::{
    node::NodeRole,
    site::{
        SiteConfig,
        gateway::{BackupLink, BackupProto, Failover},
        lines::{ApLine, Uplink, UplinkSecurity},
        node::ManagedPackage,
        wireless::{PlannedRadio, TxPower},
    },
    wifi::{Band, ChannelWidth},
};
use uniwrt_render::{Issue, Rendered};

use support::*;

fn ok(result: Result<Rendered, Vec<Issue>>) -> Rendered {
    result.unwrap_or_else(|issues| panic!("{issues:?}"))
}

fn wifi(band: Band) -> Uplink {
    Uplink::Wifi {
        band,
        ssid: "Neighbour".to_owned(),
        bssid: Some("02:00:00:00:aa:01".parse().unwrap()),
        security: UplinkSecurity::Wpa2Wpa3,
        passphrase: Some(secret(2)),
    }
}

fn line(id: u8, node: NodeId, vlan: u16, uplink: Uplink) -> ApLine {
    ApLine {
        id,
        node,
        vlan,
        uplink,
        proto: BackupProto::Dhcp,
    }
}

/// The home site with a backup port on the gateway and a neighbour's Wi-Fi at the AP.
fn site() -> SiteConfig {
    let mut site = home_site();
    site.wan.failover = Some(Failover {
        link: BackupLink::Usb {
            device: "usb0".to_owned(),
        },
        proto: BackupProto::Dhcp,
        share: uniwrt_model::site::gateway::LineShare::Backup,
    });
    site.wan.lines = vec![line(1, AP, 4093, wifi(Band::G2))];
    site
}

fn errors(result: Result<Rendered, Vec<Issue>>) -> Vec<String> {
    result
        .err()
        .unwrap()
        .into_iter()
        .map(|issue| format!("{}: {}", issue.path, issue.message))
        .collect()
}

#[test]
fn gateway_with_a_line_at_an_ap() {
    let result = run(&site(), GATEWAY, NodeRole::Gateway, &gateway_facts());
    let rendered = ok(result.clone());
    assert_eq!(rendered.services.get("mwan3"), Some(&true));
    assert_snapshot!("gateway_with_a_line_at_an_ap", show(&result));
}

#[test]
fn ap_with_a_wifi_line() {
    let result = run(&site(), AP, NodeRole::Ap, &gateway_facts());
    let rendered = ok(result.clone());
    assert_eq!(rendered.services.get("firewall"), Some(&true));
    assert_snapshot!("ap_with_a_wifi_line", show(&result));
}

#[test]
fn ap_with_a_static_port_line_on_a_vlan() {
    let mut site = site();
    site.wan.failover = None;
    site.wan.lines[0].uplink = Uplink::Port {
        port: "lan4".to_owned(),
        vlan: Some(10),
    };
    site.wan.lines[0].proto = BackupProto::Static {
        address: "192.0.2.10/24".parse().unwrap(),
        gateway: "192.0.2.1".parse().unwrap(),
        dns: vec!["192.0.2.1".parse().unwrap()],
    };
    let result = run(&site, AP, NodeRole::Ap, &gateway_facts());
    let rendered = ok(result.clone());
    let network = &rendered.packages[&ManagedPackage::Network];
    let bridge = network
        .sections_of("device")
        .find(|d| d.option("name") == Some("br-lan"))
        .unwrap();
    assert!(
        !bridge
            .get("ports")
            .unwrap()
            .items()
            .contains(&"lan4".to_owned()),
        "the line's port leaves the bridge"
    );
    assert_snapshot!("ap_with_a_static_port_line_on_a_vlan", show(&result));
    // Without wanb, the line is the gateway's second member.
    let gateway = ok(run(&site, GATEWAY, NodeRole::Gateway, &gateway_facts()));
    let mwan3 = &gateway.packages[&ManagedPackage::Mwan3];
    let policy = mwan3.section("failover").unwrap();
    assert_eq!(
        policy.get("use_member").unwrap().items(),
        ["wan_m1", "wanl1_m2"]
    );
}

#[test]
fn ap_swconfig_with_a_usb_line() {
    let mut site = pppoe_site();
    site.wan.lines = vec![line(
        2,
        AP,
        4000,
        Uplink::Usb {
            device: "usb0".to_owned(),
        },
    )];
    let result = run(&site, AP, NodeRole::Ap, &swconfig_facts());
    let rendered = ok(result.clone());
    assert!(
        rendered
            .requires
            .iter()
            .any(|r| r.package == "kmod-usb-net-rndis")
    );
    assert_snapshot!("ap_swconfig_with_a_usb_line", show(&result));
}

#[test]
fn the_line_s_client_radio_ignores_the_rf_plan() {
    let facts = gateway_facts();
    let mut site = site();
    let client = site.wan.lines[0]
        .client_radio(&facts.radios, None)
        .unwrap()
        .clone();
    let wireless = |site: &SiteConfig| {
        ok(run(site, AP, NodeRole::Ap, &facts)).packages[&ManagedPackage::Wireless].clone()
    };
    let before = wireless(&site);
    site.radio.plan.radios.push(PlannedRadio {
        node: AP,
        radio: client.name.clone(),
        band: client.band,
        channel: 11,
        width: ChannelWidth::Mhz20,
        tx_power: TxPower::Dbm(5),
    });
    // The upstream sets its channel: a plan saved before the line has no say.
    assert_eq!(wireless(&site), before);
}

#[test]
fn another_ap_carries_the_line_s_vlan_only() {
    let mut site = site();
    site.wan.lines[0].node = NodeId::new(3);
    let rendered = ok(run(&site, AP, NodeRole::Ap, &gateway_facts()));
    let network = &rendered.packages[&ManagedPackage::Network];
    let vlan = network
        .sections_of("bridge-vlan")
        .find(|s| s.option("vlan") == Some("4093"))
        .unwrap();
    assert!(
        vlan.get("ports")
            .unwrap()
            .items()
            .contains(&"bat0:t".to_owned())
    );
    assert!(network.section("uw_tr").is_none() && network.section("uw_up").is_none());
    assert_eq!(rendered.services.get("firewall"), Some(&false));
}

#[test]
fn what_keeps_a_line_from_rendering() {
    // Only an access point carries one.
    let mut gateway = site();
    gateway.wan.lines[0].node = GATEWAY;
    let found = errors(run(&gateway, GATEWAY, NodeRole::Gateway, &gateway_facts()));
    assert!(
        found
            .iter()
            .any(|e| e.starts_with("wan/lines/1: The node carries")),
        "{found:?}"
    );

    // The mesh's radio can't follow the upstream's channel.
    let mut mesh = site();
    mesh.wan.lines[0].uplink = wifi(Band::G5);
    let found = errors(run(&mesh, AP, NodeRole::Ap, &gateway_facts()));
    assert!(
        found.iter().any(|e| e.contains("the mesh doesn't use")),
        "{found:?}"
    );

    // A port the node lacks.
    let mut port = site();
    port.wan.lines[0].uplink = Uplink::Port {
        port: "lan9".to_owned(),
        vlan: None,
    };
    let found = errors(run(&port, AP, NodeRole::Ap, &gateway_facts()));
    assert!(
        found.iter().any(|e| e.contains("no Ethernet port lan9")),
        "{found:?}"
    );

    // The packages it renders into.
    let mut unmanaged = site();
    let mut config = managed(AP);
    config.managed.remove(&ManagedPackage::Firewall);
    unmanaged.nodes.retain(|n| n.node != AP);
    unmanaged.nodes.push(config);
    let found = errors(run(&unmanaged, AP, NodeRole::Ap, &gateway_facts()));
    assert!(
        found.iter().any(|e| e.contains("must manage firewall")),
        "{found:?}"
    );
}
