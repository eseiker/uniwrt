//! [`client_key`]: what the limits per client count by.

use std::net::IpAddr;

/// The address a client is counted under: an IPv6 one's /64, the smallest network a home gets,
/// whose hosts pick addresses at will; an IPv4 one's own (IPv4-mapped addresses as IPv4).
pub fn client_key(ip: IpAddr) -> IpAddr {
    match ip.to_canonical() {
        IpAddr::V6(ip) => IpAddr::V6((u128::from(ip) & !u128::from(u64::MAX)).into()),
        ip @ IpAddr::V4(_) => ip,
    }
}

#[cfg(test)]
mod tests {
    use super::client_key;

    #[test]
    fn ipv6_clients_count_by_their_64_and_mapped_ones_as_ipv4() {
        let key = |ip: &str| client_key(ip.parse().unwrap()).to_string();
        assert_eq!(key("192.168.1.20"), "192.168.1.20");
        assert_eq!(key("::ffff:192.168.1.20"), "192.168.1.20");
        assert_eq!(key("fd00:1:2:3:4:5:6:7"), "fd00:1:2:3::");
        assert_eq!(key("fd00:1:2:3::1"), key("fd00:1:2:3:ffff::9"));
        assert_ne!(key("fd00:1:2:4::1"), key("fd00:1:2:3::1"));
    }
}
