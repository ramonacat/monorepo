use std::fmt::Write;
use std::net::{IpAddr, Ipv4Addr};
use std::process::Stdio;
use std::{collections::HashMap, time::Duration};

use anyhow::Context;
use askama::Template;
use async_trait::async_trait;
use ipnet::IpNet;
use rlib::load_balancers::{GetByHostResponse, ServiceProtocol};
use rlib::networking::is_global4;
use tokio::fs;
use tokio::process::Command;
use tokio::sync::Mutex;
use tracing::{error, info};

use crate::load_balancer::{BalancerDefinition, LoadBalancer};
use crate::network::{NetdevTemplate, NetworkTemplate};
use crate::{
    linux::make_interface_name,
    systemd::NetworkUnits,
    task::{Task, TaskContext, TaskResult},
};

const NFT_RULES_PATH: &str = "/var/ramona/nft_rules";

#[derive(Debug)]
pub struct InstallLoadBalancers {
    balancer: Mutex<LoadBalancer>,
}

impl InstallLoadBalancers {
    pub fn new() -> Self {
        Self {
            balancer: Mutex::new(LoadBalancer::new()),
        }
    }

    async fn install_interfaces(
        &self,
        balancers: impl Iterator<Item = &rlib::load_balancers::LoadBalancer>,
    ) -> anyhow::Result<()> {
        let mut units = HashMap::new();

        for balancer in balancers {
            if let IpAddr::V4(ipv4) = balancer.ip
                && is_global4(&ipv4)
            {
                info!(?balancer, "global ipv4, not creating a dummy address");
                continue;
            }

            let name = make_interface_name("lb-", &balancer.ip.to_string());

            let netdev = NetdevTemplate { name: name.clone() };
            units.insert(format!("{}.netdev", balancer.ip), netdev.render()?);

            let network = NetworkTemplate {
                name,
                ip: match balancer.ip {
                    std::net::IpAddr::V4(ipv4_addr) => IpNet::new(ipv4_addr.into(), 32)?,
                    std::net::IpAddr::V6(ipv6_addr) => IpNet::new(ipv6_addr.into(), 128)?,
                },
            };
            units.insert(format!("{}.network", balancer.ip), network.render()?);
        }

        let network_units = NetworkUnits::new();
        network_units
            .replace_category("load_balancer", units)
            .await
            .context("replacing systemd units")?;

        Ok(())
    }
}

#[async_trait]
impl Task for InstallLoadBalancers {
    async fn execute(&self, context: TaskContext<'_>) -> anyhow::Result<TaskResult> {
        let ras_client = context.make_ras_client()?;
        let network_state = crate::host::networking::read(context.config).await?;

        let GetByHostResponse { balancers } = ras_client
            .get_load_balancers(context.host_identity.hostname())
            .await?;

        self.install_interfaces(balancers.iter()).await?;

        let mut rulefile = "add table ip ramona-lb\nflush table ip ramona-lb\n".to_string();
        writeln!(rulefile, "table ip ramona-lb {{")?;

        writeln!(rulefile, "chain incoming {{")?;
        writeln!(
            rulefile,
            "type nat hook prerouting priority dstnat - 15; policy accept;"
        )?;
        let mut mappings: HashMap<(u16, ServiceProtocol), u16> = HashMap::new();

        let mut tcp_port = 10000u16;
        let mut udp_port = 10000u16;

        for balancer in &balancers {
            for port in &balancer.ports {
                let protocol = match port.protocol {
                    rlib::load_balancers::ServiceProtocol::Tcp => "tcp",
                    rlib::load_balancers::ServiceProtocol::Udp => "udp",
                };

                let mapped_port = match port.protocol {
                    rlib::load_balancers::ServiceProtocol::Tcp => {
                        let port = tcp_port + 1;

                        tcp_port += 1;

                        port
                    }
                    rlib::load_balancers::ServiceProtocol::Udp => {
                        let port = udp_port;

                        udp_port += 1;

                        port
                    }
                };

                mappings.insert((port.host_port, port.protocol), mapped_port);

                // do a redirect to the same port, as `redirect to` is a terminal statement, and
                // will stop any further chains (i.e. those created by kube-proxy) from executing
                writeln!(
                    rulefile,
                    "ip daddr {} {} dport {} meta mark set meta mark or 1 ct mark set ct mark or 1 redirect to {}",
                    balancer.ip, protocol, port.exposed_port, mapped_port
                )?;
            }
        }
        writeln!(rulefile, "}}")?;
        writeln!(rulefile, "}}")?;

        fs::write(NFT_RULES_PATH, rulefile)
            .await
            .context("writing nft rules file")?;

        let output = Command::new("nft")
            .args(["-f", NFT_RULES_PATH])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("spawning the nft executable")?
            .wait_with_output()
            .await
            .context("waiting for the nft executable")?;

        if output.status.success() {
            info!(?output, "nft rules reloaded");
        } else {
            error!(?output, "nft rules reload failed");
        }

        let definitions = balancers
            .iter()
            .flat_map(|x| {
                x.ports.iter().map(|y| BalancerDefinition {
                    bind_ip: IpAddr::V4(Ipv4Addr::UNSPECIFIED),
                    bind_port: *mappings
                        .get(&(y.host_port, y.protocol))
                        .unwrap_or(&y.host_port),
                    destination_ip: network_state.main_ip().addr(),
                    destination_port: y.host_port,
                    protocol: y.protocol,
                })
            })
            .collect::<Vec<_>>();
        self.balancer.lock().await.set_balancers(&definitions);

        Ok(TaskResult::ScheduleAgainIn(Duration::from_mins(1)))
    }
}
