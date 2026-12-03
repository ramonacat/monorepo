use std::time::Duration;

use async_trait::async_trait;
use rlib::hosts::{NetworkingState, NixosState, PostHostStateRequest, WireguardState};

use crate::task::{Task, TaskContext, TaskResult};

#[derive(Debug)]
pub struct HostStateUpdate {}

impl HostStateUpdate {
    pub const fn new() -> Self {
        Self {}
    }
}

#[async_trait]
impl Task for HostStateUpdate {
    async fn execute(&self, context: TaskContext<'_>) -> anyhow::Result<TaskResult> {
        let ras_client = context.make_ras_client()?;

        let host_network_info = crate::host::networking::read(context.config).await?;
        let host_nixos_info = crate::host::nixos::read()?;

        let request_body = PostHostStateRequest {
            closure: Some(NixosState {
                current_closure: host_nixos_info.current_closure().to_string_lossy().into(),
            }),
            networking: Some(NetworkingState {
                addresses: host_network_info.addresses().cloned().collect(),
                wireguard: host_network_info.wireguard().map(|x| WireguardState {
                    listen_addresses: x.addresses().iter().map(ipnet::IpNet::addr).collect(),
                    available_ports: x.available_ports().to_vec(),
                    public_key: x.key().to_public_base64(),
                }),
                main_ip: Some(host_network_info.main_ip()),
            }),
            group_names: context.config.host_group_names.clone(),
            region: context.config.region.clone(),
            zone: context.config.zone.clone(),
            roles: context.config.roles.clone(),
        };

        ras_client
            .update_host_state(context.host_identity.hostname(), &request_body)
            .await?;

        ras_client
            .upsert_dns_record(
                "i.ramona.fun",
                &format!(
                    "{}.devices.i.ramona.fun.",
                    context.host_identity.hostname().first_label()
                ),
                "A",
                vec![host_network_info.main_ip().addr().to_string()],
                None,
            )
            .await?;

        Ok(TaskResult::ScheduleAgainIn(Duration::from_mins(1)))
    }
}
