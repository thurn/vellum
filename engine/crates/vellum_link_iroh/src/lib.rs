//! The multiplayer link over iroh: one QUIC stream between a host's app and a guest's, through
//! one of n0's relays until the two endpoints can reach each other directly.
//!
//! A host opens an [`IrohHost`] with its [`Identity`] and shares the [`Invite`] it gets back:
//! the index of its home relay in [`RELAYS`] and its endpoint key. A guest dials that invite with
//! [`IrohLink::connect`]. The connection is encrypted and authenticated with both endpoints'
//! keys, so [`PeerInfo::key`](vellum_link::PeerInfo::key) on the host's end is the guest's key.

mod identity;
mod transport;

pub use identity::Identity;
pub use transport::{IrohLink, probe_peer};

use std::{
    future::Future,
    net::Ipv4Addr,
    sync::{Arc, Mutex, PoisonError, Weak},
    time::Duration,
};

use iroh::{
    Endpoint, RelayMode, RelayUrl, Watcher,
    endpoint::{Incoming, NetReportConfig, PortmapperConfig, presets},
};
use tokio::{
    runtime::{Builder, Handle, Runtime},
    sync::mpsc,
};
use vellum_link::{Invite, LinkError};
use vellum_net::Limits;

/// The protocol both endpoints name when they connect. A later, incompatible link protocol
/// takes a new number, so that an old app and a new one refuse each other at the handshake.
pub const ALPN: &[u8] = b"vellum/game/1";

/// The production relays of the pinned iroh's default relay map, in a fixed order. An invite's
/// `relay` byte is the index of the host's home relay here, so entries are only ever appended:
/// removing or reordering one would send an older invite to the wrong relay.
pub const RELAYS: &[&str] = &[
    "https://use1-1.relay.n0.iroh.link./",
    "https://usw1-1.relay.n0.iroh.link./",
    "https://euc1-1.relay.n0.iroh.link./",
    "https://aps1-1.relay.n0.iroh.link./",
];

const RUNTIME_SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(1);

/// Which network an endpoint uses. Production uses [`Network::Relays`]; the others keep a test's
/// packets on this machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Network {
    /// The relays in [`RELAYS`], on every interface, with port mapping.
    Relays,
    /// The relays at these URLs in place of [`RELAYS`] (an invite's `relay` byte indexes this
    /// list), with the endpoint bound only on IPv4 loopback and port mapping off. A test points
    /// them at loopback, so that the endpoint sends nothing beyond the machine.
    LoopbackRelays(Vec<String>),
    /// The relays at these URLs, indexed as in [`Network::LoopbackRelays`], with no IP transport
    /// and port mapping off, so every packet of a connection crosses a relay. Two such endpoints
    /// are like two players whose networks block a direct path.
    RelayOnly(Vec<String>),
    /// No relays, bound only on IPv4 loopback. A host binds this port (0 for any free one, which
    /// [`IrohHost::port`] then reports), and a guest dials the host at this port.
    Loopback(u16),
}

/// The Tokio runtime shared by all live `IrohHost` and `IrohLink` handles.
///
/// The last handle to drop shuts the runtime down within `RUNTIME_SHUTDOWN_TIMEOUT`, so no
/// `vellum-iroh` worker threads remain after the client closes, and a later client in the same
/// process acquires a fresh runtime.
pub(crate) struct OwnedRuntime(Option<Runtime>);

impl OwnedRuntime {
    pub(crate) fn acquire() -> Result<Arc<Self>, LinkError> {
        static SHARED: Mutex<Weak<OwnedRuntime>> = Mutex::new(Weak::new());
        let mut shared = SHARED.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(existing) = shared.upgrade() {
            return Ok(existing);
        }
        let runtime = Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("vellum-iroh")
            .enable_all()
            .build()
            .map_err(io_error)?;
        let owned = Arc::new(Self(Some(runtime)));
        *shared = Arc::downgrade(&owned);
        Ok(owned)
    }

    pub(crate) fn runtime(&self) -> &Runtime {
        self.0
            .as_ref()
            .expect("owned iroh runtime is present until drop")
    }
}

impl Drop for OwnedRuntime {
    fn drop(&mut self) {
        if let Some(runtime) = self.0.take() {
            if Handle::try_current().is_ok() {
                std::thread::scope(|scope| {
                    let _ = scope
                        .spawn(|| runtime.shutdown_timeout(RUNTIME_SHUTDOWN_TIMEOUT))
                        .join();
                });
            } else {
                runtime.shutdown_timeout(RUNTIME_SHUTDOWN_TIMEOUT);
            }
        }
    }
}

/// A host's endpoint, which accepts guests' connections.
///
/// A task on the runtime takes each incoming connection and starts a handshake task for it,
/// which waits up to `limits.read` for the guest to finish QUIC, open its stream and send the
/// stream marker. Finished handshakes reach [`IrohHost::accept`] through a channel, so a peer
/// that connects and never opens a stream delays only its own handshake, not other guests'.
#[derive(Clone)]
pub struct IrohHost {
    endpoint: Endpoint,
    runtime: Arc<OwnedRuntime>,
    accepted: Arc<tokio::sync::Mutex<mpsc::UnboundedReceiver<Handshake>>>,
}

/// The outcome of one incoming connection's handshake: its connection and stream once the
/// guest has sent the stream marker, or why it failed. `LinkError::Closed` means the endpoint
/// has closed.
type Handshake = Result<transport::Accepted, LinkError>;

impl IrohHost {
    /// Open an endpoint on n0's relays within the multiplayer client's registered limits, and
    /// return it with the invite that reaches it.
    pub fn open(identity: Identity) -> Result<(Self, Invite), LinkError> {
        Self::open_on(identity, Network::Relays, Limits::MULTIPLAYER)
    }

    /// Open an endpoint on `network`, waiting on the network at most as long as `limits` says.
    /// On [`Network::Loopback`] the invite's `relay` byte is 0 and means nothing.
    pub fn open_on(
        identity: Identity,
        network: Network,
        limits: Limits,
    ) -> Result<(Self, Invite), LinkError> {
        let key = identity.public_key();
        let runtime = OwnedRuntime::acquire()?;
        let host_runtime = Arc::clone(&runtime);
        wait_within(&runtime, limits, async move {
            let relays = relay_urls(&network)?;
            let port = match network {
                Network::Loopback(port) => port,
                Network::Relays | Network::LoopbackRelays(_) | Network::RelayOnly(_) => 0,
            };
            let endpoint = bind(identity, &network, &relays, port).await?;
            let relay = if relays.is_empty() {
                0
            } else {
                wait_for_relay(&endpoint, limits).await?;
                let status = endpoint.home_relay_status().get();
                let home = status
                    .iter()
                    .find(|relay| relay.is_connected())
                    .ok_or_else(|| LinkError::Io("Vellum lost its relay connection.".into()))?;
                let index = relays.iter().position(|url| url == home.url());
                index
                    .and_then(|index| u8::try_from(index).ok())
                    .ok_or_else(|| {
                        LinkError::Io(format!("Vellum's home relay {} is not listed.", home.url()))
                    })?
            };
            let (handshakes, accepted) = mpsc::unbounded_channel();
            tokio::spawn(accept_loop(endpoint.clone(), handshakes, limits));
            Ok((
                Self {
                    endpoint,
                    runtime: host_runtime,
                    accepted: Arc::new(tokio::sync::Mutex::new(accepted)),
                },
                Invite { relay, key },
            ))
        })
    }

    /// The local port the endpoint is bound to, which a guest on [`Network::Loopback`] dials.
    pub fn port(&self) -> Option<u16> {
        self.endpoint
            .bound_sockets()
            .first()
            .map(std::net::SocketAddr::port)
    }

    /// Stop accepting and release the endpoint, including its bound socket.
    pub fn close(self) -> Result<(), LinkError> {
        wait(&self.runtime, async {
            self.endpoint.close().await;
            Ok(())
        })
    }

    /// Wait for the next guest whose handshake has finished. Each guest must open its stream
    /// within the read limit, and handshakes run side by side, so a slow one holds back no
    /// other. Fails with `LinkError::Closed` once the endpoint has closed.
    pub fn accept(&self) -> Result<IrohLink, LinkError> {
        let accepted = wait(&self.runtime, async {
            self.accepted
                .lock()
                .await
                .recv()
                .await
                .unwrap_or(Err(LinkError::Closed))
        })?;
        Ok(IrohLink::accepted(
            Arc::clone(&self.runtime),
            self.endpoint.clone(),
            accepted,
        ))
    }
}

/// Takes each connection `endpoint` receives and runs its handshake as a task of its own,
/// until the endpoint closes or every `IrohHost` handle is dropped.
async fn accept_loop(
    endpoint: Endpoint,
    handshakes: mpsc::UnboundedSender<Handshake>,
    limits: Limits,
) {
    loop {
        let incoming = tokio::select! {
            incoming = endpoint.accept() => incoming,
            () = handshakes.closed() => return,
        };
        let Some(incoming) = incoming else {
            let _ = handshakes.send(Err(LinkError::Closed));
            return;
        };
        let handshakes = handshakes.clone();
        tokio::spawn(async move {
            let handshake = tokio::time::timeout(limits.read, handshake(incoming))
                .await
                .unwrap_or_else(|_| {
                    Err(LinkError::Refused(
                        "The guest did not open a Vellum stream.".into(),
                    ))
                });
            // A send fails only once the host is gone, which drops the connection.
            let _ = handshakes.send(handshake);
        });
    }
}

/// Finish QUIC with `incoming` and read the stream marker of the stream the guest opens.
async fn handshake(incoming: Incoming) -> Handshake {
    let connection = incoming.await.map_err(io_error)?;
    let (send, receive) = connection.accept_bi().await.map_err(io_error)?;
    transport::Accepted::read_marker(connection, send, receive).await
}

/// The relays `network` uses, in invite order.
pub(crate) fn relay_urls(network: &Network) -> Result<Vec<RelayUrl>, LinkError> {
    let parse = |url: &str| {
        url.parse::<RelayUrl>()
            .map_err(|_| LinkError::Refused(format!("The relay URL {url} is invalid.")))
    };
    match network {
        Network::Relays => RELAYS.iter().map(|url| parse(url)).collect(),
        Network::LoopbackRelays(urls) | Network::RelayOnly(urls) => urls.iter().map(|url| parse(url)).collect(),
        Network::Loopback(_) => Ok(Vec::new()),
    }
}

async fn wait_for_relay(endpoint: &Endpoint, limits: Limits) -> Result<(), LinkError> {
    tokio::time::timeout(limits.connect, endpoint.online())
        .await
        .map_err(|_| LinkError::Io("Vellum could not reach its relay.".into()))
}

/// An endpoint on `network` using `relays`, bound to `local_port` (0 for any) when `network`
/// keeps to loopback.
pub(crate) async fn bind(
    identity: Identity,
    network: &Network,
    relays: &[RelayUrl],
    local_port: u16,
) -> Result<Endpoint, LinkError> {
    // Minimal supplies TLS without publishing endpoint addresses to a DNS service.
    let builder = Endpoint::builder(presets::Minimal)
        .secret_key(identity.0)
        .alpns(vec![ALPN.to_vec()]);
    let builder = if relays.is_empty() {
        builder.relay_mode(RelayMode::Disabled)
    } else {
        builder.relay_mode(RelayMode::custom(relays.iter().cloned()))
    };
    let builder = match network {
        Network::Relays => builder,
        Network::LoopbackRelays(_) | Network::Loopback(_) => local_only(builder, local_port)?,
        Network::RelayOnly(_) => relay_only(builder),
    };
    builder.bind().await.map_err(io_error)
}

/// `builder` bound only on IPv4 loopback at `local_port`, with no port mapping and the smallest
/// network report, so that the endpoint opens no socket a remote host could reach.
fn local_only(
    builder: iroh::endpoint::Builder,
    local_port: u16,
) -> Result<iroh::endpoint::Builder, LinkError> {
    builder
        .portmapper_config(PortmapperConfig::Disabled)
        .net_report_config(NetReportConfig::minimal())
        .clear_ip_transports()
        .bind_addr((Ipv4Addr::LOCALHOST, local_port))
        .map_err(io_error)
}

/// `builder` with no IP transport and no port mapping. Its network report keeps the HTTPS probes,
/// from which iroh picks a home relay: [`NetReportConfig::minimal`] turns them off, and then
/// [`Endpoint::online`] never returns.
fn relay_only(builder: iroh::endpoint::Builder) -> iroh::endpoint::Builder {
    builder
        .portmapper_config(PortmapperConfig::Disabled)
        .net_report_config(
            NetReportConfig::default()
                .https_probes(true)
                .captive_portal_check(false),
        )
        .clear_ip_transports()
}

pub(crate) fn wait<T: Send>(
    runtime: &OwnedRuntime,
    future: impl Future<Output = Result<T, LinkError>> + Send,
) -> Result<T, LinkError> {
    let runtime = runtime.runtime();
    if Handle::try_current().is_ok() {
        // The caller may be on another Tokio runtime's thread, which may not enter a second
        // runtime while it is already driving a task.
        std::thread::scope(|scope| {
            scope
                .spawn(|| runtime.block_on(future))
                .join()
                .map_err(|_| LinkError::Closed)
        })?
    } else {
        runtime.block_on(future)
    }
}

/// [`wait`] for `future`, giving up once it has taken longer than `limits.total`.
pub(crate) fn wait_within<T: Send>(
    runtime: &OwnedRuntime,
    limits: Limits,
    future: impl Future<Output = Result<T, LinkError>> + Send,
) -> Result<T, LinkError> {
    wait(runtime, async move {
        tokio::time::timeout(limits.total, future)
            .await
            .map_err(|_| LinkError::Io("Vellum's connection took too long.".into()))?
    })
}

pub(crate) fn io_error(error: impl std::fmt::Display) -> LinkError {
    LinkError::Io(error.to_string())
}
