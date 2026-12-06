use std::{sync::Arc, time::Duration};

use tokio::{
    net::{TcpListener, TcpStream},
    sync::Notify,
};
use tracing::{error, info, warn};

use crate::load_balancer::{Balancer, BalancerDefinition, ExponentialBackoff};

#[derive(Debug)]
pub struct TcpBalancer {
    shutdown: Arc<Notify>,
}

impl TcpBalancer {
    pub fn new(definition: BalancerDefinition) -> Self {
        let shutdown = Arc::new(Notify::new());

        tokio::spawn({
            let shutdown = shutdown.clone();
            async move {
                let mut exponential_backoff =
                    ExponentialBackoff::new(Duration::from_secs(10), Duration::from_millis(10));

                'outer: loop {
                    let listener =
                        TcpListener::bind((definition.bind_ip, definition.bind_port)).await;
                    let listener = match listener {
                        Ok(listener) => {
                            exponential_backoff.reset();

                            listener
                        }
                        Err(error) => {
                            error!(?error, ?definition, "load balancer failed to bind");
                            exponential_backoff.backoff().await;

                            continue;
                        }
                    };

                    loop {
                        let accept = tokio::select! {
                            a = listener.accept() => a,
                            () = shutdown.notified() => {
                                break 'outer;
                            }
                        };
                        let (server_stream, client_address) = match accept {
                            Ok(connection) => connection,
                            Err(e) => {
                                error!(?e, "failed to accept a connection");
                                break;
                            }
                        };
                        info!(?client_address, ?listener, "accepted connection");

                        Self::handle_client(server_stream, definition, shutdown.clone());
                    }
                }

                info!(?definition, "load balancer shutting down");
            }
        });

        Self { shutdown }
    }

    fn handle_client(
        mut client_stream: TcpStream,
        definition: BalancerDefinition,
        shutdown: Arc<Notify>,
    ) {
        tokio::spawn(async move {
            let backend_stream = tokio::time::timeout(
                Duration::from_secs(5),
                TcpStream::connect((definition.destination_ip, definition.destination_port)),
            )
            .await;
            let mut backend_stream = match backend_stream {
                Ok(Ok(stream)) => stream,
                Ok(Err(error)) => {
                    error!(
                        ?client_stream,
                        ?definition,
                        ?error,
                        "backend connection error"
                    );
                    return;
                }
                Err(elapsed) => {
                    error!(
                        ?client_stream,
                        ?definition,
                        ?elapsed,
                        "backend connection timeout"
                    );
                    return;
                }
            };
            let result = tokio::select! {
                c = tokio::io::copy_bidirectional(&mut client_stream, &mut backend_stream) => c,
                () = shutdown.notified() => {
                    info!(?backend_stream, ?client_stream, "shutting down, copy interrupted");
                    return;
                }
            };

            match result {
                Ok(_) => {}
                Err(error) => {
                    warn!(
                        ?client_stream,
                        ?backend_stream,
                        ?error,
                        "connection closed unexpectedly"
                    );
                }
            }
        });
    }
}

impl Balancer for TcpBalancer {}

impl Drop for TcpBalancer {
    fn drop(&mut self) {
        self.shutdown.notify_waiters();
    }
}
