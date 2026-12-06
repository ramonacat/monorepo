mod tcp;
mod udp;

use std::{cmp::min, collections::HashMap, net::IpAddr, time::Duration};

use rlib::load_balancers::ServiceProtocol;
use tokio::time::sleep;

use crate::load_balancer::{tcp::TcpBalancer, udp::UdpBalancer};

#[derive(Debug)]
pub struct LoadBalancer {
    listeners: HashMap<BalancerDefinition, Box<dyn Balancer>>,
}

#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
pub struct BalancerDefinition {
    pub bind_ip: IpAddr,
    pub bind_port: u16,
    pub destination_ip: IpAddr,
    pub destination_port: u16,
    pub protocol: ServiceProtocol,
}

trait Balancer: std::fmt::Debug + Send {}

impl LoadBalancer {
    pub fn new() -> Self {
        Self {
            listeners: HashMap::new(),
        }
    }

    pub fn set_balancers(&mut self, definitions: &[BalancerDefinition]) {
        self.listeners
            .retain(|definition, _| definitions.iter().any(|x| x == definition));

        for definition in definitions {
            if self.listeners.contains_key(definition) {
                continue;
            }

            self.listeners
                .insert(*definition, spawn_balancer(*definition));
        }
    }
}

fn spawn_balancer(definition: BalancerDefinition) -> Box<dyn Balancer + 'static> {
    match definition.protocol {
        ServiceProtocol::Tcp => Box::new(TcpBalancer::new(definition)),
        ServiceProtocol::Udp => Box::new(UdpBalancer::new(definition)),
    }
}

struct ExponentialBackoff {
    max_backoff_time: Duration,
    base_time: Duration,

    retries: u32,
}

impl ExponentialBackoff {
    pub const fn new(max_backoff_time: Duration, base_time: Duration) -> Self {
        Self {
            max_backoff_time,
            base_time,
            retries: 0,
        }
    }

    pub const fn reset(&mut self) {
        self.retries = 0;
    }

    pub async fn backoff(&mut self) {
        let sleep_time = self.base_time * 10u32.saturating_pow(self.retries);

        sleep(min(sleep_time, self.max_backoff_time)).await;

        self.retries = self.retries.saturating_add(1);
    }
}
