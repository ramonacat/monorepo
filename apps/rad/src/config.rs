use anyhow::Context;
use ipnet::IpNet;
use rlib::config::SecretValue;
use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;

use serde::Deserialize;

use crate::state::StateManager;

#[derive(Debug, Deserialize)]
#[serde(tag = "endpoint")]
pub enum WireguardEndpoint {
    InitiatorOnly,
    Auto {
        available_ports: Option<Vec<u16>>,
    },
    Specified {
        host: String,
        available_ports: Option<Vec<u16>>,
    },
}

#[derive(Debug, Deserialize)]
pub struct Wireguard {
    #[serde(flatten)]
    pub endpoint: WireguardEndpoint,
    pub key_file: PathBuf,
}

#[derive(Debug, Deserialize)]
pub struct MikrotikWireguard {
    #[serde(flatten)]
    #[allow(
        unused,
        reason = "TODO this needs to actually be used to allow mikrotik to be a responder"
    )]
    pub endpoint: WireguardEndpoint,
    pub key_path: PathBuf,
}

#[derive(Debug, Deserialize)]
pub struct Mikrotik {
    pub endpoint: SocketAddr,
    pub username: String,
    pub password: SecretValue<String>,
    pub wireguard: MikrotikWireguard,
}

#[derive(Debug, Deserialize, Clone, Copy)]
pub enum RoutingInterfaceKind {
    Tunnel,
    Broadcast,
    Passive,
}

#[derive(Debug, Deserialize, Clone)]
pub struct RoutingInterface {
    pub name_pattern: String,
    pub cost: u32,
    pub kind: RoutingInterfaceKind,
}

#[derive(Debug, Deserialize)]
pub struct Routing {
    pub interfaces: Vec<RoutingInterface>,
    pub bird_config: PathBuf,
    pub filter_import: String,
    pub filter_export: String,
    pub additional_config: String,
}

#[derive(Debug, Deserialize)]
pub struct Configuration {
    pub certificate: PathBuf,
    pub key: PathBuf,
    pub wireguard: Option<Wireguard>,
    pub mikrotik: Option<Mikrotik>,
    pub routing: Option<Routing>,
    // TODO add defaults for paths so they don't all have to be configured?
    pub state: PathBuf,
    pub host_group_names: Vec<String>,
    pub home_subnet: IpNet,
    pub region: String,
    pub zone: String,
    pub roles: Vec<String>,
}

impl Configuration {
    pub fn state(&self) -> StateManager {
        StateManager::new(&self.state)
    }
}

pub fn read() -> Result<Configuration, anyhow::Error> {
    let path = crate::env::config_path()?;
    let file = fs::File::open(&path).with_context(|| {
        format!(
            "failed to open the config file {} for reading",
            path.display()
        )
    })?;
    let config: Configuration = serde_json::from_reader(file)
        .with_context(|| format!("failed to parse config file {}", path.display()))?;

    Ok(config)
}
