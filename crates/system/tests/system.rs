//! Rendered configs on OpenWrt (TESTING.md, System), on scripts/test-system.sh's topology:
//! `isp ═ gw ═ ap`. Each test renders a site for the gateway (and the AP) from their facts,
//! applies it and checks what uci, fw4 and netifd make of it.

use std::time::Duration;

use uniwrt_model::node::NodeRole;
use uniwrt_system::{
    Node, has_ipv4, ipv4, needs, render_for,
    site::{self, AP, GATEWAY, ISP_NET, ISP_PPPOE, ISP_VLAN_NET, Uplink},
};

const UP: Duration = Duration::from_secs(45);

fn gw() -> Node {
    Node::new("uniwrt-system-gw")
}

fn ap() -> Node {
    Node::new("uniwrt-system-ap")
}

fn in_subnet(status: &serde_json::Value, prefix: &str) -> bool {
    has_ipv4(status) && ipv4(status).iter().any(|a| a.starts_with(prefix))
}

/// Renders `site` for the gateway and applies it; with nftables, checks that fw4 accepts the
/// firewall and loads it.
fn gateway(site: &uniwrt_model::site::SiteConfig) -> Node {
    let gw = gw();
    let rendered = render_for(site, &gw, GATEWAY, NodeRole::Gateway);
    gw.apply(&rendered);
    if needs("nftables") {
        let check = gw.run("fw4 check", &[], &[]);
        // fw4 notes the includes packages bring (miniupnpd's chains); anything else is a
        // complaint.
        let complaints = check
            .stderr
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with("[!] Automatically including "))
            .count();
        assert!(
            check.ok && complaints == 0,
            "fw4 check: {}{}",
            check.stdout,
            check.stderr
        );
        gw.sh("nft list table inet fw4 >/dev/null", &[]);
    }
    gw
}

/// Renders `site` for the AP, applies it, and waits for its management address from the
/// gateway's DHCP server.
fn access_point(site: &uniwrt_model::site::SiteConfig) -> Node {
    let ap = ap();
    let rendered = render_for(site, &ap, AP, NodeRole::Ap);
    assert_eq!(rendered.services.get("dnsmasq"), Some(&false));
    ap.apply(&rendered);
    ap.wait_interface("lan", UP, |s| in_subnet(s, "10.0.0."));
    ap
}

/// The AP reaches the ISP through the gateway: forwarding and masquerading work.
fn reaches_isp(ap: &Node, address: &str) {
    if needs("nftables") {
        ap.sh(r#"ping -c 3 -W 2 "$1" >/dev/null"#, &[address]);
    }
}

#[test]
#[ignore = "needs scripts/test-system.sh's topology"]
fn defaults_behind_dhcp() {
    let site = site::defaults(Uplink::Dhcp);
    let gw = gateway(&site);
    gw.wait_interface("wan", UP, |s| in_subnet(s, ISP_NET));
    // Without VLANs, br-lan is the plain bridge OpenWrt ships.
    gw.wait_interface("lan", UP, |s| {
        ipv4(s) == ["10.0.0.1/24"] && s["l3_device"] == "br-lan"
    });
    let ap = access_point(&site);
    reaches_isp(&ap, "192.0.2.1");
}

#[test]
#[ignore = "needs scripts/test-system.sh's topology"]
fn home_behind_vlan_201() {
    if !needs("8021q") {
        return;
    }
    let site = site::home(Uplink::DhcpVlan);
    let gw = gateway(&site);
    gw.wait_interface("wan", UP, |s| {
        in_subnet(s, ISP_VLAN_NET) && s["l3_device"] == "eth1.201"
    });
    for (network, vid, address) in [
        ("lan", 1, "10.0.0.1/24"),
        ("iot", 30, "10.0.30.1/24"),
        ("guest", 40, "10.0.40.1/24"),
        ("securitycams", 50, "10.0.50.1/24"),
    ] {
        gw.wait_interface(network, UP, |s| {
            ipv4(s) == [address] && s["l3_device"] == format!("br-lan.{vid}").as_str()
        });
    }
    let trunk = ["1PU", "30", "40", "50"].map(str::to_owned).to_vec();
    assert_eq!(gw.bridge_vlans().get("eth0"), Some(&trunk));
    if needs("nftables") {
        // fw4 takes the 12-character zone name whole.
        let rules = gw.sh("nft list table inet fw4", &[]);
        assert!(
            rules.contains(r#"iifname "br-lan.50" jump input_securitycams"#),
            "{rules}"
        );
        // IoT's clients may reach the mDNS repeater (D-136).
        assert!(rules.contains("Allow-mDNS-iot"), "{rules}");
    }
    // The repeater runs between the LAN and IoT and listens on 5353 (0x14E9).
    let ps = gw.sh("ps w", &[]);
    assert!(
        ps.lines()
            .any(|l| l.contains("mdns-repeater") && l.ends_with("br-lan.1 br-lan.30")),
        "{ps}"
    );
    let udp = gw.sh("cat /proc/net/udp", &[]);
    assert!(udp.contains(":14E9"), "{udp}");

    // dnsmasq's init script takes the LAN's options and network boot (the AP's lease below shows
    // it serves with them).
    let conf = gw.sh("cat /var/etc/dnsmasq.conf.*", &[]);
    for line in [
        "dhcp-option=lan,6,10.0.0.1",
        "dhcp-option=lan,42,10.0.0.1",
        "dhcp-option=lan,15,home.arpa",
        "dhcp-option=lan,26,1400",
        "dhcp-boot=tag:lan,netboot.xyz.efi,nas,10.0.0.40",
    ] {
        assert!(conf.lines().any(|l| l == line), "{line} in:\n{conf}");
    }

    let ap = access_point(&site);
    assert_eq!(ap.bridge_vlans().get("eth0"), Some(&trunk));
    for network in ["iot", "guest", "securitycams"] {
        ap.wait_interface(network, UP, |s| s["up"] == true);
    }
    reaches_isp(&ap, "198.51.100.1");

    // A network restart makes new devices, which the repeater's sockets lost: the footprint's
    // interface hook starts it again, in the mDNS group on both (D-136).
    gw.sh(
        r#"printf '%s' "$1" >/etc/hotplug.d/iface/90-uniwrt && /etc/init.d/network restart"#,
        &[include_str!("../../../node-agent/txn/uniwrt-hotplug")],
    );
    let deadline = std::time::Instant::now() + UP;
    loop {
        // The devices in 224.0.0.251's group (FB0000E0 in /proc/net/igmp).
        let joined = gw.sh(
            r"awk '/^[0-9]/ { dev = $2 } /FB0000E0/ { print dev }' /proc/net/igmp",
            &[],
        );
        let joined: Vec<&str> = joined.lines().collect();
        if joined.contains(&"br-lan.1") && joined.contains(&"br-lan.30") {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the repeater rejoined mDNS"
        );
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

#[test]
#[ignore = "needs scripts/test-system.sh's topology"]
fn static_uplink() {
    let gw = gateway(&site::defaults(Uplink::Static));
    gw.wait_interface("wan", UP, |s| ipv4(s) == ["192.0.2.2/24"]);
    gw.sh("ping -c 3 -W 2 192.0.2.1 >/dev/null", &[]);
}

#[test]
#[ignore = "needs scripts/test-system.sh's topology"]
fn pppoe_uplink() {
    if !needs("pppoe") {
        return;
    }
    let gw = gateway(&site::defaults(Uplink::Pppoe));
    gw.wait_interface("wan", UP, |s| {
        in_subnet(s, ISP_PPPOE) && s["l3_device"] == "pppoe-wan"
    });
    gw.sh("ping -c 3 -W 2 203.0.113.1 >/dev/null", &[]);
}

#[test]
#[ignore = "needs scripts/test-system.sh's topology"]
fn sqm_shapes_the_wan_and_mwan3_reads_its_config() {
    use uniwrt_model::site::gateway::{BackupLink, BackupProto, Failover, Sqm};
    let mut site = site::defaults(Uplink::Static);
    site.wan.sqm = Some(Sqm {
        download_kbps: 50_000,
        upload_kbps: 10_000,
        overhead: Some(38),
        autotune: false,
    });
    // A backup that isn't plugged in: mwan3 must still read the config and track the WAN.
    site.wan.failover = Some(Failover {
        link: BackupLink::Usb {
            device: "usb0".to_owned(),
        },
        proto: BackupProto::Dhcp,
        share: uniwrt_model::site::gateway::LineShare::Backup,
    });
    let gw = gateway(&site);
    gw.wait_interface("wan", UP, |s| ipv4(s) == ["192.0.2.2/24"]);
    let tracked = gw.sh("mwan3 interfaces 2>&1 || true", &[]);
    assert!(tracked.contains("interface wan is"), "{tracked}");
    assert!(tracked.contains("interface wanb is"), "{tracked}");
    if !needs("sch_cake") || !needs("ifb") {
        return;
    }
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    loop {
        let qdisc = gw.sh("tc qdisc show dev eth1", &[]);
        if qdisc.contains("cake") && qdisc.contains("bandwidth 10Mbit") {
            let ingress = gw.sh("tc qdisc show dev ifb4eth1", &[]);
            assert!(ingress.contains("bandwidth 50Mbit"), "{ingress}");
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "no cake on eth1: {qdisc}"
        );
        std::thread::sleep(Duration::from_secs(1));
    }
}

#[test]
#[ignore = "needs scripts/test-system.sh's topology"]
fn forwards_dmz_and_upnp() {
    use std::net::Ipv4Addr;

    use uniwrt_model::site::firewall::{ForwardProto, PortForward, PortRange};
    let mut site = site::defaults(Uplink::Static);
    site.firewall.forwards = vec![PortForward {
        name: "NAS".to_owned(),
        enabled: true,
        proto: ForwardProto::TcpUdp,
        ports: PortRange::one(8443),
        to: Ipv4Addr::new(10, 0, 0, 40),
        to_port: Some(443),
        source: None,
        reflection: true,
    }];
    site.firewall.dmz = Some(Ipv4Addr::new(10, 0, 0, 50));
    assert!(site.firewall.upnp.enabled, "a new site's default");
    let gw = gateway(&site);
    gw.wait_interface("wan", UP, |s| ipv4(s) == ["192.0.2.2/24"]);
    // miniupnpd's init script takes the package: secure mode, listening on the LAN.
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while !gw.run("pgrep miniupnpd", &[], &[]).ok {
        assert!(
            std::time::Instant::now() < deadline,
            "miniupnpd isn't running"
        );
        std::thread::sleep(Duration::from_secs(1));
    }
    let conf = gw.sh("cat /var/etc/miniupnpd.conf", &[]);
    for line in [
        "listening_ip=br-lan",
        "secure_mode=yes",
        "enable_natpmp=yes",
    ] {
        assert!(conf.lines().any(|l| l == line), "{line} in:\n{conf}");
    }
    // The agent reads its lease file with the DHCP leases.
    assert_eq!(gw.facts().port_mappings, []);
    if needs("nftables") {
        let rules = gw.sh("nft list table inet fw4", &[]);
        for dnat in ["dnat ip to 10.0.0.40:443", "dnat ip to 10.0.0.50"] {
            assert!(rules.contains(dnat), "{dnat} in:\n{rules}");
        }
        assert!(rules.contains("chain upnp_forward"), "{rules}");
    }
}

#[test]
#[ignore = "needs scripts/test-system.sh's topology"]
fn the_adoption_port_reaches_a_factory_device_and_nothing_more() {
    use uniwrt_core::MacAddr;
    use uniwrt_model::site::adoption::AdoptionPort;
    use uniwrt_node::adoption_port as port;
    let mut site = site::defaults(Uplink::Dhcp);
    site.adoption_port = Some(AdoptionPort::new("eth2"));
    let gw = gateway(&site);
    gw.wait_interface("uw_adopt", UP, |s| ipv4(s) == ["192.168.1.250/24"]);
    let members = |bridge: &str| gw.sh("ls \"/sys/class/net/$1/brif\"", &[bridge]);
    assert_eq!(members("br-adopt").trim(), "eth2");
    assert!(!members("br-lan").contains("eth2"));
    // The gateway reaches the factory device (stock OpenWrt at 192.168.1.1), and takes no
    // address from its DHCP server or router advertisements.
    gw.sh("ping -c 1 -W 3 192.168.1.1", &[]);
    let fac = Node::new("uniwrt-system-fac");
    // What the controller's look reads (uniwrt_node::adoption_port), on both ends.
    let status = gw.sh("ubus call network.interface.uw_adopt status", &[]);
    assert!(port::segment_up(&status, AdoptionPort::DEFAULT), "{status}");
    let lan_mac: MacAddr = fac
        .sh("cat /sys/class/net/br-lan/address", &[])
        .trim()
        .parse()
        .unwrap();
    let arp = gw.sh("cat /proc/net/arp", &[]);
    assert_eq!(
        port::neighbor(&arp, AdoptionPort::FACTORY, port::BRIDGE),
        Some(lan_mac),
        "{arp}"
    );
    let identity = fac.sh(&port::identity().argv[2], &[]);
    let label = fac.sh(
        "jsonfilter -q -i /etc/board.json -e '@.system.label_macaddr' || true",
        &[],
    );
    if label.trim().is_empty() {
        assert_eq!(port::identity_mac(&identity), Some(lan_mac), "{identity}");
    }
    let board = port::Board::parse(&fac.sh("ubus call system board", &[])).unwrap();
    let release = std::env::var("UNIWRT_SYSTEM_RELEASE").unwrap_or_default();
    assert!(
        !board.release.version.is_empty() && release.contains(&board.release.version),
        "{board:?} on {release}"
    );
    std::thread::sleep(Duration::from_secs(5));
    assert_eq!(
        ipv4(&gw.interface("uw_adopt").unwrap()),
        ["192.168.1.250/24"]
    );
    let global = gw.sh("ip -6 addr show dev br-adopt scope global", &[]);
    assert!(global.trim().is_empty(), "{global}");
    // netifd turns IPv6 off on the bridge where it can: a container's /proc/sys is read-only.
    let read_only = "grep -q '^proc /proc/sys proc ro,' /proc/mounts";
    if !gw.run(read_only, &[], &[]).ok {
        let off = gw.sh("cat /proc/sys/net/ipv6/conf/br-adopt/disable_ipv6", &[]);
        assert_eq!(off.trim(), "1");
    }
    if !needs("nftables") {
        return;
    }
    // Nothing on the segment reaches the gateway.
    let ping = fac.run("ping -c 1 -W 3 192.168.1.250", &[], &[]);
    assert!(
        !ping.ok,
        "the gateway answered the factory device:\n{}",
        ping.stdout
    );
}

/// Path C's lend (D-107): the factory device, staged as an access point would be, drops
/// 192.168.1.1, and takes a lease from the gateway's LAN while the adoption port is lent (on a
/// bridge that filters VLANs: the LAN untagged, nothing else). The port goes back to the
/// segment when the lend ends, at its deadline, not while kept, and once its link stays down.
#[test]
#[ignore = "needs scripts/test-system.sh's topology"]
fn a_staged_factory_device_takes_a_lease_while_the_adoption_port_is_lent() {
    use uniwrt_model::site::adoption::AdoptionPort;
    use uniwrt_node::adoption_port::{self as port, Lent};

    /// Ends the lend and puts the factory device back as it shipped, whatever the test's
    /// outcome.
    struct Restore<'a> {
        gw: &'a Node,
        fac: &'a Node,
        factory: std::collections::BTreeMap<String, uniwrt_uci::Package>,
    }
    impl Drop for Restore<'_> {
        fn drop(&mut self) {
            self.gw.exec(&port::end_lend("eth2"));
            self.fac.run("ip link set eth0 up", &[], &[]);
            let on = std::collections::BTreeMap::from([("dnsmasq", true), ("odhcpd", true)]);
            self.fac.write_packages(&self.factory, &on);
        }
    }

    let mut site = site::home(Uplink::Dhcp);
    site.adoption_port = Some(AdoptionPort::new("eth2"));
    let gw = gateway(&site);
    // A stock AP on the LAN would offer the device its own 192.168.1.0/24.
    access_point(&site);
    let segment_up = |gw: &Node| {
        gw.wait_interface("uw_adopt", UP, |s| ipv4(s) == ["192.168.1.250/24"]);
    };
    segment_up(&gw);
    let fac = Node::new("uniwrt-system-fac");
    let restore = Restore {
        factory: fac.packages(),
        gw: &gw,
        fac: &fac,
    };
    let staging = uniwrt_render::staging(&restore.factory).unwrap();
    fac.write_packages(&staging.packages, &staging.services);
    fac.wait_interface("lan", UP, |s| ipv4(s).is_empty());

    let lend = |request: uniwrt_node::ExecRequest| {
        let run = gw.exec(&request);
        assert!(run.ok, "{}{}", run.stdout, run.stderr);
        Lent::parse(&run.stdout)
    };
    let in_bridge = |bridge: &str| {
        gw.run(r#"[ -e "/sys/class/net/$1/brif/eth2" ]"#, &[bridge], &[])
            .ok
    };
    let back = |within: Duration| {
        let start = std::time::Instant::now();
        while in_bridge("br-lan") {
            assert!(start.elapsed() < within, "eth2 is still lent");
            std::thread::sleep(Duration::from_millis(500));
        }
        assert!(in_bridge("br-adopt"));
        segment_up(&gw);
    };
    let ten_minutes = Duration::from_secs(600);
    assert_eq!(
        lend(port::lend("eth2", "lan", ten_minutes)),
        Some(Lent::Lent)
    );
    assert_eq!(
        lend(port::lend("eth2", "lan", ten_minutes)),
        Some(Lent::Busy)
    );
    assert!(in_bridge("br-lan") && !in_bridge("br-adopt"));
    let untagged: Vec<String> = gw.bridge_vlans()["eth0"]
        .iter()
        .filter(|vlan| vlan.ends_with("PU"))
        .cloned()
        .collect();
    assert_eq!(gw.bridge_vlans().get("eth2"), Some(&untagged));
    fac.wait_interface("lan", UP, |s| in_subnet(s, "10.0.0."));
    let mac = fac.sh("cat /sys/class/net/br-lan/address", &[]);
    let leases = gw.sh("cat /tmp/dhcp.leases", &[]);
    assert!(leases.contains(mac.trim()), "{mac} in {leases}");
    assert_eq!(lend(port::end_lend("eth2")), Some(Lent::Ended));
    back(Duration::from_secs(5));
    assert_eq!(lend(port::end_lend("eth2")), Some(Lent::Ended));

    // The deadline gives it back; kept, the lend outlasts it, until the link stays down.
    assert_eq!(
        lend(port::lend("eth2", "lan", Duration::from_secs(4))),
        Some(Lent::Lent)
    );
    back(Duration::from_secs(15));
    assert_eq!(
        lend(port::lend("eth2", "lan", Duration::from_secs(4))),
        Some(Lent::Lent)
    );
    assert_eq!(lend(port::keep("eth2")), Some(Lent::Kept));
    std::thread::sleep(Duration::from_secs(10));
    assert!(in_bridge("br-lan"));
    fac.sh("ip link set eth0 down", &[]);
    back(Duration::from_secs(25));
    drop(restore);
    gw.wait_interface("uw_adopt", UP, |s| ipv4(s) == ["192.168.1.250/24"]);
    gw.sh(
        "ping -c 1 -W 5 192.168.1.1 >/dev/null || ping -c 1 -W 10 192.168.1.1",
        &[],
    );
}
