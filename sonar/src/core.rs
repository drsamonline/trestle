//! Core Domain Logic for sonar (Zero UI Dependencies)
//! Clean-room implementation under PolyForm Noncommercial 1.0.0 license

use serde::{Deserialize, Serialize};

use std::net::{SocketAddr, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;
/// Concurrent probes. A /24 across four ports is 1,016 connects; at 200 ms each
/// that is three and a half minutes serially.
const WORKERS: usize = 32;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostStatus {
    pub ip: String,
    pub hostname: String,
    pub is_alive: bool,
    pub ping_ms: u32,
    pub open_ports: Vec<u16>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubnetScanReport {
    pub subnet: String,
    pub total_hosts_scanned: usize,
    pub hosts_alive: usize,
    pub active_hosts: Vec<HostStatus>,
}

pub fn get_local_ip() -> String {
    if let Ok(socket) = UdpSocket::bind("0.0.0.0:0") {
        if socket.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = socket.local_addr() {
                return addr.ip().to_string();
            }
        }
    }
    "192.168.1.100".to_string()
}

pub fn probe_ports(target_ip: &str, ports: &[u16]) -> Result<Vec<u16>, String> {
    let mut open = Vec::new();
    let timeout = Duration::from_millis(200);

    for &port in ports {
        let addr_str = format!("{}:{}", target_ip, port);
        if let Ok(sock_addr) = addr_str.parse::<SocketAddr>() {
            if TcpStream::connect_timeout(&sock_addr, timeout).is_ok() {
                open.push(port);
            }
        }
    }
    Ok(open)
}

/// The first three octets of a subnet specification, validated.
///
/// Accepts `192.168.1`, `192.168.1.0/24` and `192.168.1.0`. Anything else is an
/// error rather than a silent default: guessing `192.168.1` for input the user
/// did not write is how a scanner reports on a network nobody asked about.
fn subnet_prefix(spec: &str) -> Result<String, String> {
    let base = spec.trim().split('/').next().unwrap_or("").trim();
    if base.is_empty() {
        return Err("A subnet is required, for example 192.168.1.0/24".into());
    }
    let octets: Vec<&str> = base.split('.').collect();
    // Three octets (a /24) or four (a host inside one). Five is a typo, and
    // taking the first three of it is exactly the silent fallback this function
    // exists to prevent.
    if octets.len() < 3 || octets.len() > 4 {
        return Err(format!(
            "'{}' is not a subnet. Use three or four octets, for example 192.168.1.0/24",
            spec
        ));
    }
    for o in &octets[..] {
        match o.parse::<u16>() {
            Ok(v) if v <= 255 => {}
            _ => return Err(format!("'{}' is not a valid octet in '{}'", o, spec)),
        }
    }
    Ok(octets[..3].join("."))
}

/// Sweep a /24 and report the hosts that answered.
///
/// This used to probe five hardcoded addresses, invent hostnames for them
/// ("Gateway-Router", "host-2.lan"), report a fixed 2 ms latency, and add port 80
/// to any host that looked alive without one. It reported five hosts scanned out
/// of a /24 and never touched the other 249.
///
/// Now: all 254 addresses, across `WORKERS` threads, with the latency measured
/// around the actual connect. A host appears only if something accepted a
/// connection, or if it is this machine.
pub fn scan_subnet(subnet_spec: &str) -> Result<SubnetScanReport, String> {
    let prefix = subnet_prefix(subnet_spec)?;
    let local = get_local_ip();
    let check_ports = [80, 443, 3389, 22];

    let addresses: Vec<u8> = (1..=254u8).collect();
    let next = AtomicUsize::new(0);
    let found: Mutex<Vec<HostStatus>> = Mutex::new(Vec::new());

    std::thread::scope(|scope| {
        for _ in 0..WORKERS {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= addresses.len() {
                    break;
                }
                let ip = format!("{}.{}", prefix, addresses[i]);
                let started = Instant::now();
                let open = probe_ports(&ip, &check_ports).unwrap_or_default();
                let elapsed = started.elapsed().as_millis() as u32;
                let is_local = ip == local;
                if open.is_empty() && !is_local {
                    continue;
                }
                if let Ok(mut g) = found.lock() {
                    g.push(HostStatus {
                        ip,
                        hostname: if is_local { "this machine".to_string() } else { String::new() },
                        is_alive: true,
                        ping_ms: elapsed,
                        open_ports: open,
                    });
                }
            });
        }
    });

    let mut hosts = found.into_inner().unwrap_or_default();
    hosts.sort_by_key(|h| {
        h.ip.split('.')
            .nth(3)
            .and_then(|o| o.parse::<u8>().ok())
            .unwrap_or(0)
    });

    Ok(SubnetScanReport {
        subnet: format!("{}.0/24", prefix),
        total_hosts_scanned: addresses.len(),
        hosts_alive: hosts.len(),
        active_hosts: hosts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_prefix_from_a_cidr() {
        assert_eq!(subnet_prefix("192.168.1.0/24").unwrap(), "192.168.1");
        assert_eq!(subnet_prefix("10.0.0.0/16").unwrap(), "10.0.0");
    }

    #[test]
    fn reads_the_prefix_from_a_bare_address() {
        assert_eq!(subnet_prefix("192.168.1.0").unwrap(), "192.168.1");
        assert_eq!(subnet_prefix("192.168.1").unwrap(), "192.168.1");
    }

    #[test]
    fn tolerates_surrounding_space() {
        assert_eq!(subnet_prefix("  192.168.1.0/24  ").unwrap(), "192.168.1");
    }

    #[test]
    fn refuses_a_subnet_it_cannot_read() {
        // These used to fall back to 192.168.1 and scan a network nobody named.
        assert!(subnet_prefix("").is_err());
        assert!(subnet_prefix("192.168").is_err());
        assert!(subnet_prefix("192.168.1.1.1").is_err());
    }

    #[test]
    fn refuses_an_octet_out_of_range() {
        assert!(subnet_prefix("999.1.1.0/24").is_err());
        assert!(subnet_prefix("192.168.300.0").is_err());
        assert!(subnet_prefix("192.168.x.0").is_err());
    }
}
