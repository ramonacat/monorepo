use std::{
    fmt::Display,
    net::{IpAddr, Ipv4Addr, SocketAddr},
};

use crate::hosts::Hostname;

#[derive(Debug, Clone)]
pub enum HostnameOrAddress {
    Hostname(Hostname),
    Address(IpAddr),
}

impl Display for HostnameOrAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HostnameOrAddress::Hostname(hostname) => write!(f, "{}", hostname),
            HostnameOrAddress::Address(ip_addr) => write!(f, "{}", ip_addr),
        }
    }
}

#[derive(Debug)]
pub struct Endpoint(HostnameOrAddress, u16);

impl Endpoint {
    pub fn new_hostname(hostname: Hostname, port: u16) -> Self {
        Self(HostnameOrAddress::Hostname(hostname), port)
    }

    pub fn from_socket_addr(addr: SocketAddr) -> Self {
        Self(HostnameOrAddress::Address(addr.ip()), addr.port())
    }

    pub fn host(&self) -> &HostnameOrAddress {
        &self.0
    }

    pub fn port(&self) -> u16 {
        self.1
    }
}

// this is basically a copy of Ipv4Addr::is_global from the standard library (it's unstable, but
// it is correct enough, so it's fine)
pub const fn is_global4(address: &Ipv4Addr) -> bool {
    !(address.octets()[0] == 0 // "This network"
        || address.is_private()
        || address.octets()[0] == 100 && (address.octets()[1] & 0b1100_0000 == 0b0100_0000)
        || address.is_loopback()
        || address.is_link_local()
        // addresses reserved for future protocols (`192.0.0.0/24`)
        // .9 and .10 are documented as globally reachable so they're excluded
        || (
            address.octets()[0] == 192 && address.octets()[1] == 0 && address.octets()[2] == 0
            && address.octets()[3] != 9 && address.octets()[3] != 10
        )
        || address.is_documentation()
        || address.octets()[0] == 198 && (address.octets()[1] & 0xfe) == 18
        || address.octets()[0] & 240 == 240 && !address.is_broadcast()
        || address.is_broadcast())
}
