//! A relay on IPv4 loopback for tests of the multiplayer link. An endpoint on
//! [`TestRelay::network`] has no IP transport, so two of them reach each other only through the
//! relay, as two players do whose networks block a direct path.

use std::{net::Ipv4Addr, num::NonZeroU32};

use iroh_relay::server::{ClientRateLimit, RelayConfig, Server, ServerConfig};
use tokio::runtime::{Builder, Runtime};
use vellum_link_iroh::Network;

/// A relay server over plain HTTP, with a Tokio runtime of its own. It stops when dropped.
pub struct TestRelay {
    url: String,
    port: u16,
    // Fields drop in this order: the server's tasks are aborted before their runtime shuts down.
    _server: Server,
    _runtime: Runtime,
}

impl TestRelay {
    /// A relay that forwards as fast as it can. Panics if it cannot listen on loopback.
    pub fn start() -> Self {
        Self::spawn(0, None)
    }

    /// A relay on `port`, where an earlier one that has been dropped listened, so that the
    /// endpoints of that one find it again. Panics if it cannot listen there.
    pub fn start_on(port: u16) -> Self {
        Self::spawn(port, None)
    }

    /// The loopback port the relay listens on.
    pub fn port(&self) -> u16 {
        self.port
    }

    /// A relay that reads at most `bytes_per_second` from each of its clients. Panics if
    /// `bytes_per_second` is zero.
    pub fn throttled(bytes_per_second: u32) -> Self {
        let rate = NonZeroU32::new(bytes_per_second).expect("a relay's rate is not zero");
        Self::spawn(0, Some(ClientRateLimit::new(rate)))
    }

    /// The network of an endpoint that reaches others only through this relay.
    pub fn network(&self) -> Network {
        Network::RelayOnly(vec![self.url.clone()])
    }

    fn spawn(port: u16, client_rx: Option<ClientRateLimit>) -> Self {
        let runtime = Builder::new_multi_thread()
            .worker_threads(1)
            .thread_name("vellum-test-relay")
            .enable_all()
            .build()
            .expect("the relay's runtime starts");
        let mut relay = RelayConfig::new((Ipv4Addr::LOCALHOST, port));
        relay.limits.client_rx = client_rx;
        let mut config = ServerConfig::default();
        config.relay = Some(relay);
        let server = runtime
            .block_on(Server::spawn(config))
            .expect("the relay listens on loopback");
        let address = server.http_addr().expect("the relay serves HTTP");
        Self {
            url: format!("http://{address}"),
            port: address.port(),
            _server: server,
            _runtime: runtime,
        }
    }
}
