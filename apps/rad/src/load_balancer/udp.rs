use std::{
    collections::HashMap,
    net::{IpAddr, SocketAddr},
    sync::Arc,
    time::Duration,
};

use tokio::{net::UdpSocket, sync::Notify};
use tracing::{debug, error, info};

use crate::load_balancer::{Balancer, BalancerDefinition, ExponentialBackoff};

#[derive(Debug)]
pub struct UdpBackendConnection {
    backend: Arc<UdpSocket>,
}

impl UdpBackendConnection {
    pub async fn new(
        bind_ip: IpAddr,
        backend_address: SocketAddr,
        client: Arc<UdpSocket>,
        client_address: SocketAddr,
        shutdown: Arc<Notify>,
    ) -> Result<Self, std::io::Error> {
        let backend = UdpSocket::bind((bind_ip, 0)).await?;
        let backend = Arc::new(backend);

        {
            let backend = backend.clone();
            tokio::spawn(async move {
                let _ = tracing::error_span!(
                    "udp backend",
                    ?client,
                    ?client_address,
                    ?backend,
                    ?backend_address
                )
                .enter();

                match backend.connect(backend_address).await {
                    Ok(()) => {}
                    Err(error) => {
                        error!(
                            ?error,
                            ?backend_address,
                            ?client,
                            ?client_address,
                            "failed to connect to backend"
                        );
                    }
                }

                let mut buffer = vec![0; 64 * 1024].into_boxed_slice();

                loop {
                    debug!(
                        ?backend,
                        ?backend_address,
                        "waiting to receive from backend"
                    );

                    let recv = tokio::select! {
                        r = backend.recv(&mut buffer) => r,
                        () = shutdown.notified() => {
                            break;
                        }
                    };

                    let length = match recv {
                        Ok(length) => length,
                        Err(error) => {
                            error!(
                                ?error,
                                ?backend,
                                ?client,
                                ?client_address,
                                "failed to receive from the backend"
                            );

                            return;
                        }
                    };

                    match client.send_to(&buffer[..length], client_address).await {
                        Ok(_) => {}
                        Err(error) => {
                            error!(
                                ?error,
                                ?backend,
                                ?client,
                                "failed to send backend response back to the client"
                            );
                        }
                    }
                }

                info!("shutting down");
            })
        };

        Ok(Self { backend })
    }

    pub async fn receive(&self, buffer: &[u8]) -> Result<(), std::io::Error> {
        let length = self.backend.send(buffer).await?;

        if length != buffer.len() {
            return Err(std::io::Error::other("failed to send the full length"));
        }

        Ok(())
    }
}

#[derive(Debug)]
pub struct UdpBalancer {
    shutdown: Arc<Notify>,
}

impl UdpBalancer {
    pub fn new(definition: BalancerDefinition) -> Self {
        let shutdown = Arc::new(Notify::new());
        let mut backoff =
            ExponentialBackoff::new(Duration::from_secs(10), Duration::from_millis(10));

        tokio::spawn({
            let shutdown = shutdown.clone();
            async move {
                'outer: loop {
                    let socket = UdpSocket::bind((definition.bind_ip, definition.bind_port)).await;
                    let socket = match socket {
                        Ok(socket) => socket,
                        Err(error) => {
                            error!(?error, ?definition, "load balancer failed to bind");

                            backoff.backoff().await;
                            continue;
                        }
                    };
                    let socket = Arc::new(socket);

                    let mut backend_connections: HashMap<SocketAddr, UdpBackendConnection> =
                        HashMap::new();

                    let mut buffer = vec![0; 64 * 1024].into_boxed_slice();
                    loop {
                        let recv = tokio::select! {
                            r = socket.recv_from(&mut buffer) => r,
                            () = shutdown.notified() => {
                                break 'outer;
                            }
                        };
                        let (length, client_address) = match recv {
                            Ok(x) => x,
                            Err(error) => {
                                error!(?error, ?definition, "failed to receive");

                                break;
                            }
                        };

                        let client = backend_connections.get(&client_address);
                        let receive_result = if let Some(client) = client {
                            client.receive(&buffer[..length]).await
                        } else {
                            let backend = UdpBackendConnection::new(
                                definition.bind_ip,
                                SocketAddr::new(
                                    definition.destination_ip,
                                    definition.destination_port,
                                ),
                                socket.clone(),
                                client_address,
                                shutdown.clone(),
                            )
                            .await;
                            let backend = match backend {
                                Ok(client) => client,
                                Err(ref error) => {
                                    error!(
                                        ?error,
                                        ?backend,
                                        ?client_address,
                                        ?definition,
                                        "failed to spawn a backend"
                                    );

                                    continue;
                                }
                            };

                            let result = backend.receive(&buffer[..length]).await;

                            backend_connections.insert(client_address, backend);

                            result
                        };

                        match receive_result {
                            Ok(()) => {}
                            Err(error) => {
                                error!(
                                    ?client_address,
                                    ?definition,
                                    ?error,
                                    "failed to proxy to backend"
                                );

                                backend_connections.remove(&client_address);
                            }
                        }
                    }
                }
            }
        });
        Self { shutdown }
    }
}

impl Balancer for UdpBalancer {}

impl Drop for UdpBalancer {
    fn drop(&mut self) {
        self.shutdown.notify_waiters();
    }
}
