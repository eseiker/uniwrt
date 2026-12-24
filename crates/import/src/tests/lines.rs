//! Lines at access points (D-169): render's sites with a line import exactly, from the gateway
//! and the line's AP; without the AP, the line stays as the base had it, else raw.

use uniwrt_core::NodeId;
use uniwrt_model::{
    node::NodeRole,
    site::{
        SiteConfig,
        gateway::{BackupLink, BackupProto, Failover},
        lines::{ApLine, Uplink, UplinkSecurity},
    },
    wifi::Band,
};
use uniwrt_render::Secrets as _;

use super::{
    Found, assert_lossless,
    golden::round_trip,
    run,
    support::{AP, GATEWAY, gateway_facts, home_site, pppoe_site, secret, secrets, swconfig_facts},
};
use crate::Fate;

fn line(id: u8, vlan: u16, uplink: Uplink, proto: BackupProto) -> ApLine {
    ApLine {
        id,
        node: AP,
        vlan,
        uplink,
        proto,
    }
}

fn wifi(security: UplinkSecurity) -> Uplink {
    Uplink::Wifi {
        band: Band::G2,
        ssid: "Neighbour".to_owned(),
        bssid: Some("02:00:00:00:aa:01".parse().unwrap()),
        security,
        passphrase: security.needs_passphrase().then(|| secret(2)),
    }
}

/// The lines with their passphrases' values in place of the references.
fn plain(
    site: &SiteConfig,
    get: impl Fn(&uniwrt_model::site::SecretRef) -> Option<String>,
) -> Vec<(ApLine, Option<String>)> {
    site.wan
        .lines
        .iter()
        .map(|line| {
            let mut line = line.clone();
            let value = match &mut line.uplink {
                Uplink::Wifi { passphrase, .. } => passphrase.take().and_then(|s| get(&s)),
                _ => None,
            };
            (line, value)
        })
        .collect()
}

#[test]
fn lines_at_access_points_import_exactly() {
    let static_ip = BackupProto::Static {
        address: "192.0.2.10/24".parse().unwrap(),
        gateway: "192.0.2.1".parse().unwrap(),
        dns: vec!["192.0.2.1".parse().unwrap()],
    };
    let backup = Failover {
        link: BackupLink::Usb {
            device: "usb0".to_owned(),
        },
        proto: BackupProto::Dhcp,
        share: uniwrt_model::site::gateway::LineShare::Backup,
    };
    let port = Uplink::Port {
        port: "lan4".to_owned(),
        vlan: Some(10),
    };
    let usb = Uplink::Usb {
        device: "usb0".to_owned(),
    };
    let cases = [
        (
            home_site(),
            Some(backup),
            line(1, 4093, wifi(UplinkSecurity::Wpa2Wpa3), BackupProto::Dhcp),
            gateway_facts(),
            None,
        ),
        (
            home_site(),
            None,
            line(5, 4000, wifi(UplinkSecurity::Open), BackupProto::Dhcp),
            gateway_facts(),
            Some("10.255.9.0/24"),
        ),
        (
            home_site(),
            None,
            line(3, 4090, port, static_ip),
            gateway_facts(),
            None,
        ),
        (
            pppoe_site(),
            None,
            line(2, 4000, usb, BackupProto::Dhcp),
            swconfig_facts(),
            None,
        ),
    ];
    for (mut site, failover, line, ap_facts, transit) in cases {
        site.wan.failover = failover;
        site.wan.lines = vec![line];
        if let Some(transit) = transit {
            site.wan.transit = transit.parse().unwrap();
        }
        let import = round_trip(
            &site,
            &[
                (GATEWAY, NodeRole::Gateway, gateway_facts()),
                (AP, NodeRole::Ap, ap_facts.clone()),
            ],
        );
        assert_eq!(import.site.wan.transit, site.wan.transit);
        assert_eq!(import.site.wan.failover, site.wan.failover);
        // Into the defaults, a static uplink's DNS servers, which aren't on the AP, are lost.
        let mut expected = site.clone();
        for line in &mut expected.wan.lines {
            if let BackupProto::Static { dns, .. } = &mut line.proto {
                dns.clear();
            }
        }
        assert_eq!(
            plain(&import.site, |s| import.secrets.get(s).cloned()),
            plain(&expected, |s| secrets().get(s).map(str::to_owned)),
        );
        // Into the site itself, they stay.
        let found: Vec<Found> = [
            (GATEWAY, NodeRole::Gateway, gateway_facts()),
            (AP, NodeRole::Ap, ap_facts),
        ]
        .into_iter()
        .map(|(node, role, facts)| super::golden::render_found(&site, node, role, facts))
        .collect();
        let again = run(&site, &found);
        assert_eq!(
            again
                .site
                .wan
                .lines
                .iter()
                .map(|l| &l.proto)
                .collect::<Vec<_>>(),
            site.wan.lines.iter().map(|l| &l.proto).collect::<Vec<_>>(),
        );
    }
}

#[test]
fn lines_keep_their_failover_order() {
    let mut site = home_site();
    let other = NodeId::new(3);
    site.wan.lines = vec![
        ApLine {
            node: other,
            ..line(
                7,
                4000,
                Uplink::Usb {
                    device: "usb0".to_owned(),
                },
                BackupProto::Dhcp,
            )
        },
        line(2, 4001, wifi(UplinkSecurity::Wpa2), BackupProto::Dhcp),
    ];
    site.nodes.push(super::support::managed(other));
    let import = round_trip(
        &site,
        &[
            (GATEWAY, NodeRole::Gateway, gateway_facts()),
            (AP, NodeRole::Ap, gateway_facts()),
            (other, NodeRole::Ap, gateway_facts()),
        ],
    );
    let order: Vec<(u8, NodeId)> = import
        .site
        .wan
        .lines
        .iter()
        .map(|l| (l.id, l.node))
        .collect();
    assert_eq!(order, [(7, other), (2, AP)]);
}

#[test]
fn a_line_whose_ap_isn_t_imported() {
    let mut site = home_site();
    site.wan.lines = vec![line(1, 4093, wifi(UplinkSecurity::Wpa2), BackupProto::Dhcp)];
    let rendered = super::golden::render_found(&site, GATEWAY, NodeRole::Gateway, gateway_facts());
    // The base holds it: it stays.
    let import = run(&site, std::slice::from_ref(&rendered));
    assert_lossless(&import);
    assert_eq!(import.site.wan.lines, site.wan.lines);
    // It doesn't: `wanl1` stays raw, and its member and track with it.
    let import = run(&home_site(), &[rendered]);
    assert_lossless(&import);
    assert_eq!(import.site.wan.lines, []);
    let wanl1 = import.nodes[0]
        .sections
        .iter()
        .find(|s| s.package == "network" && s.name.as_deref() == Some("wanl1"))
        .unwrap();
    assert_eq!(wanl1.fate, Fate::Raw);
}
