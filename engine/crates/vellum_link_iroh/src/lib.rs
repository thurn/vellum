//! The multiplayer link over iroh: one QUIC stream between a host's app and a guest's, through
//! one of n0's relays until the two endpoints can reach each other directly.
//!
//! A host opens an [`IrohHost`] with its [`Identity`] and shares the [`Invite`] it gets back:
//! the index of its home relay in [`RELAYS`] and its endpoint key. A guest dials that invite with
//! [`IrohLink::connect`]. The connection is encrypted and authenticated with both endpoints'
//! keys, so [`PeerInfo::key`](vellum_link::PeerInfo::key) on the host's end is the guest's key.
//!
//! An app makes one [`Endpoints`] and hosts, joins and searches through it, because a relay
//! serves only one endpoint per key. The free-standing functions, such as [`IrohHost::open_on`]
//! and [`IrohLink::connect_on`], each bind an endpoint of their own and are for tests.

mod endpoints;
mod host;
mod identity;
mod search;
mod transport;

pub use endpoints::{Endpoints, Reached};
pub use host::IrohHost;
pub use identity::Identity;
pub use search::{Cancel, Search};
pub use transport::{IrohLink, probe_peer};

use std::{
    future::Future,
    net::Ipv4Addr,
    sync::{Arc, Mutex, PoisonError, Weak},
    time::Duration,
};

use iroh::{
    Endpoint, RelayMode, RelayUrl,
    endpoint::{NetReportConfig, PortmapperConfig, presets},
};
use tokio::runtime::{Builder, Handle, Runtime};
use vellum_link::LinkError;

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

/// Which network an endpoint uses. Production uses [`Network::Relays`], or
/// [`Network::relays_only`] when the player asks for it; the others keep a test's packets on this
/// machine.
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

impl Network {
    /// The relays in [`RELAYS`] and no direct path, so that two apps on one network still play
    /// across the internet. One such endpoint is enough: a direct path needs both ends.
    #[must_use]
    pub fn relays_only() -> Self {
        Self::RelayOnly(RELAYS.iter().map(|&url| url.to_owned()).collect())
    }
}

/// The Tokio runtime shared by all live endpoints, each of which holds it.
///
/// The last endpoint to close shuts the runtime down within `RUNTIME_SHUTDOWN_TIMEOUT`, so no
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

/// The relays `network` uses, in invite order.
pub(crate) fn relay_urls(network: &Network) -> Result<Vec<RelayUrl>, LinkError> {
    let parse = |url: &str| {
        url.parse::<RelayUrl>()
            .map_err(|_| LinkError::Refused(format!("The relay URL {url} is invalid.")))
    };
    match network {
        Network::Relays => RELAYS.iter().map(|url| parse(url)).collect(),
        Network::LoopbackRelays(urls) | Network::RelayOnly(urls) => {
            urls.iter().map(|url| parse(url)).collect()
        }
        Network::Loopback(_) => Ok(Vec::new()),
    }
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
    let mut report = NetReportConfig::minimal();
    report.https_probes = true;
    builder
        .portmapper_config(PortmapperConfig::Disabled)
        .net_report_config(report)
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

pub(crate) fn io_error(error: impl std::fmt::Display) -> LinkError {
    LinkError::Io(error.to_string())
}
