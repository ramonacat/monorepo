#![deny(clippy::all, clippy::pedantic, clippy::nursery, warnings)]

mod gateway;
mod load_balancer;

use std::{sync::Arc, time::Duration};

use kube_leader_election::{LeaseLock, LeaseLockResult};
use serde::Deserialize;
use tokio::sync::Notify;
use tracing::info;
use uuid::Uuid;

use kube::Client;
use rlib::ras_client::{RasClient, RasConnectionConfig};

#[derive(Debug, Deserialize)]
struct Config {
    host_group_id: Uuid,
    public_host_group_id: Option<Uuid>,
    dns_zones: Vec<String>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().init();
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .unwrap();

    let client = Client::try_default().await.unwrap();

    let leadership = LeaseLock::new(
        client.clone(),
        client.default_namespace(),
        kube_leader_election::LeaseLockParams {
            lease_name: "ramona/roperator-lock".to_string(),
            holder_id: "ramona/roperator".to_string(),
            lease_ttl: Duration::from_secs(10),
        },
    );

    let start = Arc::new(Notify::new());
    let shutdown = Arc::new(Notify::new());

    {
        let shutdown = shutdown.clone();
        let start = start.clone();
        tokio::spawn(async move {
            loop {
                let lease = leadership.try_acquire_or_renew().await;

                match lease {
                    Ok(lease) => match lease {
                        LeaseLockResult::Acquired(lease) => {
                            tracing::debug!(?lease, "lease acquired");

                            start.notify_waiters();
                        }
                        LeaseLockResult::NotAcquired(lease) => {
                            tracing::debug!(?lease, "lease not acquired");

                            shutdown.notify_waiters();
                        }
                    },
                    Err(error) => {
                        shutdown.notify_waiters();

                        tracing::error!(?error, "failed to acquire lease");
                        return;
                    }
                }
            }
        });
    }

    loop {
        tokio::select! {
            () = start.notified() => {},
            () = shutdown.notified() => { info!("shutdown requested"); break; },
            _ = tokio::signal::ctrl_c() => { info!("termination signal received"); break; }
        };

        let ras_client = RasClient::new(RasConnectionConfig::LocalUnencrypted).unwrap();

        let lb_controller =
            load_balancer::controller(ras_client.clone(), client.clone(), shutdown.clone());
        let gateway_controller = gateway::controller(ras_client, client.clone(), shutdown.clone());

        tokio::join!(lb_controller, gateway_controller);
    }

    info!("terminating");
}
