#![deny(clippy::all, clippy::pedantic, clippy::nursery, warnings)]

// TODO add a mode where this service runs and validates the config (even just checking if it parses
// should be helpful) and run it during nix builds to avoid deploying broken configs
mod bird;
mod config;
mod env;
mod host;
mod io;
mod linux;
mod load_balancer;
mod mikrotik;
mod network;
mod state;
mod systemd;
mod task;

use std::{
    ops::Add,
    time::{Duration, SystemTime},
};

use tokio::time::sleep;
use tracing::{Level, debug, error, info, trace, warn};

use crate::task::{
    Task, TaskContext, generate_bird_config::GenerateBirdConfig,
    host_state_update::HostStateUpdate, install_load_balancers::InstallLoadBalancers,
    mikrotik_tunnel_update::MikrotikWireguardTunnelUpdate,
    wireguard_peer_update::WireguardPeerUpdate,
};

const MAX_BACKOFF_STEPS: u32 = 8;

#[derive(Debug)]
struct TaskState {
    next_run_at: Option<SystemTime>,
    backoff_step: Option<u32>,
    task: Box<dyn Task>,
}

impl TaskState {
    fn new<T: Task + 'static>(task: T) -> Self {
        Self {
            next_run_at: Some(SystemTime::now()),
            backoff_step: None,
            task: Box::new(task),
        }
    }
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_max_level(Level::DEBUG)
        .init();

    let mut tasks = vec![
        TaskState::new(HostStateUpdate::new()),
        TaskState::new(MikrotikWireguardTunnelUpdate::new()),
        TaskState::new(WireguardPeerUpdate::new()),
        TaskState::new(GenerateBirdConfig::new()),
        TaskState::new(InstallLoadBalancers::new()),
    ];

    loop {
        let config = config::read().expect("failed to read configuration file");
        let host_identity =
            host::identity::read(&config).expect("failed to retrieve the host's identity");
        let now = SystemTime::now();

        for task in &mut tasks {
            trace!(?task, "processing task");

            let Some(next_run_at) = task.next_run_at else {
                debug!(?task, "not scheduled to run");

                continue;
            };

            if next_run_at > now {
                trace!(?task, ?now, "not scheduled to run yet");

                continue;
            }

            info!(?task, "executing");
            let context = TaskContext::new(&config, &host_identity);
            let result = task.task.execute(context).await;
            info!(?task, ?result, "executed");

            match result {
                Ok(t) => {
                    task.backoff_step = None;

                    match t {
                        task::TaskResult::Done => {
                            info!(?task, "task done");
                            task.next_run_at = None;
                        }
                        task::TaskResult::ScheduleAgainIn(duration) => {
                            info!(?task, "task scheduled again");

                            task.next_run_at = Some(now.add(duration));
                        }
                    }
                }
                Err(e) => {
                    warn!(?task, error=?e, "task failed");

                    let backoff_step = task.backoff_step.unwrap_or(0);
                    if backoff_step < MAX_BACKOFF_STEPS {
                        let delay = Duration::from_secs(2u64.pow(backoff_step));
                        task.next_run_at = Some(now.add(delay));
                        task.backoff_step = Some(backoff_step + 1);
                    } else {
                        error!(?task, "backoff limit reached");

                        panic!("backoff limit reached");
                    }
                }
            }
        }

        let done_tasks = tasks.extract_if(.., |x| x.next_run_at.is_none());

        for task in done_tasks {
            info!(?task, "task garbage collected");
        }

        // TODO it'd probably make sense to have some scheduling algorithm that sleeps for as long as needed, instead of rechecking the tasks every 10s
        sleep(Duration::from_secs(10)).await;
    }
}
