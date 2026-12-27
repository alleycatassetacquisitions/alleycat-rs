use anyhow::{Context, Result, bail};
use std::net::Ipv4Addr;

pub(super) fn resolve_ip(file_ip: Option<&str>) -> Result<Ipv4Addr> {
    let shell_ip = std::env::var("MQTT_VENUE_IP").ok();
    match configured_ip(shell_ip.as_deref().or(file_ip))? {
        Some(ip) => Ok(ip),
        None => detect_ip(),
    }
}

fn configured_ip(value: Option<&str>) -> Result<Option<Ipv4Addr>> {
    let Some(value) = value.filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let ip: Ipv4Addr = value
        .parse()
        .context("MQTT_VENUE_IP must be an IPv4 address")?;
    if ip.is_unspecified() || ip.is_multicast() || ip.is_broadcast() {
        bail!("Set MQTT_VENUE_IP to the server's LAN IPv4 address");
    }
    Ok(Some(ip))
}

#[cfg(unix)]
fn detect_ip() -> Result<Ipv4Addr> {
    use nix::ifaddrs::getifaddrs;
    use nix::net::if_::InterfaceFlags;

    let interfaces =
        getifaddrs().context("Could not list network interfaces. Set MQTT_VENUE_IP manually")?;
    let candidates = interfaces.filter_map(|interface| {
        if !interface
            .flags
            .contains(InterfaceFlags::IFF_UP | InterfaceFlags::IFF_RUNNING)
        {
            return None;
        }
        let ip = interface.address?.as_sockaddr_in()?.ip();
        Some((interface.interface_name, ip))
    });
    select_ip(candidates)
}

#[cfg(not(unix))]
fn detect_ip() -> Result<Ipv4Addr> {
    bail!("Set MQTT_VENUE_IP to the server's LAN IPv4 address on this platform")
}

#[cfg(any(unix, test))]
fn select_ip(interfaces: impl Iterator<Item = (String, Ipv4Addr)>) -> Result<Ipv4Addr> {
    // Only consider common Ethernet and Wi-Fi names. Docker bridges and VPNs
    // can have private addresses too.
    let mut candidates = interfaces.filter(|(name, ip)| {
        ip.is_private()
            && (name.starts_with("en") || name.starts_with("eth") || name.starts_with("wl"))
    });
    let Some((name, ip)) = candidates.next() else {
        bail!("No private Ethernet or Wi-Fi IPv4 address found. Set MQTT_VENUE_IP manually");
    };
    if let Some((other, other_ip)) = candidates.next() {
        bail!(
            "Multiple LAN addresses found ({name}: {ip}, {other}: {other_ip}). Set MQTT_VENUE_IP to the address reachable by the RDNs"
        );
    }
    println!("Detected venue address: {ip} ({name})");
    Ok(ip)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_address_must_identify_one_host() {
        assert_eq!(configured_ip(None).unwrap(), None);
        assert_eq!(configured_ip(Some("")).unwrap(), None);
        assert_eq!(
            configured_ip(Some("192.168.1.20")).unwrap(),
            Some(Ipv4Addr::new(192, 168, 1, 20))
        );
        for value in ["invalid", "0.0.0.0", "224.0.0.1", "255.255.255.255"] {
            assert!(configured_ip(Some(value)).is_err(), "{value}");
        }
    }

    #[test]
    fn detects_common_macos_and_linux_lan_interfaces_among_virtual_networks() {
        let lan_ip = Ipv4Addr::new(192, 168, 1, 20);
        for name in ["en0", "eth0", "enp3s0", "ens18", "wlan0", "wlp2s0"] {
            let interfaces = [
                ("bridge100".to_owned(), Ipv4Addr::new(192, 168, 139, 3)),
                ("docker0".to_owned(), Ipv4Addr::new(172, 17, 0, 1)),
                ("utun0".to_owned(), Ipv4Addr::new(10, 0, 0, 1)),
                (name.to_owned(), lan_ip),
            ];
            assert_eq!(select_ip(interfaces.into_iter()).unwrap(), lan_ip);
        }
    }

    #[test]
    fn requires_an_override_without_a_unique_private_lan_address() {
        let unsuitable = [
            ("en0".to_owned(), Ipv4Addr::new(203, 0, 113, 1)),
            ("docker0".to_owned(), Ipv4Addr::new(172, 17, 0, 1)),
        ];
        assert!(select_ip(unsuitable.into_iter()).is_err());

        let ambiguous = [
            ("eno1".to_owned(), Ipv4Addr::new(10, 1, 1, 2)),
            ("wlan0".to_owned(), Ipv4Addr::new(192, 168, 1, 3)),
        ];
        assert!(select_ip(ambiguous.into_iter()).is_err());
    }
}
