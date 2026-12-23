//! The one iroh endpoint per key that hosting, joining and searching for open games share.
//!
//! A relay delivers the traffic for a key only to the endpoint that registered with that key
//! last. When each operation bound an endpoint of its own, a search for open games took the
//! relay's traffic away from the room the same app was hosting or the game it was joining, and
//! the other player's join timed out.

use std::{
    collections::HashMap,
    future::poll_fn,
    pin::pin,
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    task::Poll,
    time::Duration,
};

use iroh::{Endpoint, EndpointAddr, EndpointId, RelayUrl, TransportAddr, Watcher};
use tokio::{
    task::{JoinHandle, JoinSet},
    time::timeout,
};
use vellum_link::{Invite, LinkError};
use vellum_net::Limits;

use crate::{
    Identity, IrohHost, IrohLink, Network, OwnedRuntime, RUNTIME_SHUTDOWN_TIMEOUT, Search, bind,
    host::{CurrentHost, accept_loop},
    relay_urls,
    transport::{Opened, dial, host_address},
    wait,
};

/// The longest a dial waits for the app's home relay before it goes ahead without one.
const RELAY_HEAD_START: Duration = Duration::from_secs(3);

/// How far a dial has got, as [`Endpoints::connect_reporting`] tells its caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reached {
    /// The app's endpoint is bound.
    Endpoint,
    /// The endpoint is connected to its home relay, so the app is not offline.
    Relay,
    /// The host answered, and the connection to it is open.
    Dial,
    /// The stream to the host is open and its marker is written.
    Stream,
}

/// The endpoints of one app, one for each public key it uses.
///
/// Each endpoint binds on first use. It closes once this value and every [`IrohHost`] and
/// [`IrohLink`] made from it are gone, including a dropped link that is still sending its last
/// frames. The Tokio runtime shuts down with the last endpoint.
pub struct Endpoints {
    network: Network,
    /// Held across a bind, so that two simultaneous first uses bind once. A new handle to a
    /// node that nothing else uses is made only while this is held.
    binding: tokio::sync::Mutex<()>,
    nodes: Mutex<HashMap<[u8; 32], Arc<Node>>>,
    /// The number of the last host asked for.
    hosts: AtomicU64,
}

impl Endpoints {
    /// Endpoints on `network`, none of them bound yet.
    ///
    /// On [`Network::Loopback`] the port is the one that hosting binds, when it is the first use
    /// of its key, and the one that [`Endpoints::connect`] and [`Endpoints::probe`] dial.
    #[must_use]
    pub fn new(network: Network) -> Self {
        Self {
            network,
            binding: tokio::sync::Mutex::new(()),
            nodes: Mutex::new(HashMap::new()),
            hosts: AtomicU64::new(0),
        }
    }

    /// Accept guests on the endpoint of `identity`, and return the host with the invite that
    /// reaches it. The host asked for last replaces any other on this endpoint, whichever of them
    /// reaches the relay first.
    /// Fails with [`LinkError::NoRelay`] when no relay answers. On [`Network::Loopback`] the
    /// invite's `relay` byte is 0 and means nothing.
    pub fn host(
        &self,
        identity: Identity,
        limits: Limits,
    ) -> Result<(IrohHost, Invite), LinkError> {
        let key = identity.public_key();
        let number = self.hosts.fetch_add(1, Ordering::Relaxed) + 1;
        let port = match self.network {
            Network::Loopback(port) => port,
            Network::Relays | Network::LoopbackRelays(_) | Network::RelayOnly(_) => 0,
        };
        let runtime = OwnedRuntime::acquire()?;
        self.run(&runtime, key, limits, async {
            let node = self.node(identity, port, &runtime).await?;
            let relay = if node.relays.is_empty() {
                0
            } else {
                node.failed.store(true, Ordering::Release);
                timeout(limits.connect, node.endpoint.online())
                    .await
                    .map_err(|_| LinkError::NoRelay)?;
                node.failed.store(false, Ordering::Release);
                node.home_relay().ok_or(LinkError::NoRelay)?
            };
            Ok((IrohHost::start(node, number, limits), Invite { relay, key }))
        })
    }

    /// Dial the host named by `invite` from the endpoint of `identity`. Fails with
    /// [`LinkError::Refused`] when the host's app has no room open, and with
    /// [`LinkError::NoRelay`] when nothing answered and this app has reached no relay.
    pub fn connect(
        &self,
        identity: Identity,
        invite: &Invite,
        limits: Limits,
    ) -> Result<IrohLink, LinkError> {
        self.connect_reporting(identity, invite, limits, &|_, _| {})
    }

    /// [`Endpoints::connect`], which tells `report` each stage it reaches, with the index in
    /// [`RELAYS`](crate::RELAYS) of the home relay once there is one.
    pub fn connect_reporting(
        &self,
        identity: Identity,
        invite: &Invite,
        limits: Limits,
        report: &(dyn Fn(Reached, Option<u8>) + Sync),
    ) -> Result<IrohLink, LinkError> {
        let address = host_address(invite, &self.network)?;
        let runtime = OwnedRuntime::acquire()?;
        self.run(&runtime, identity.public_key(), limits, async {
            let node = self.node(identity, 0, &runtime).await?;
            // Set before the dial, so that a dial cut off by `limits.total` counts as failed.
            node.failed.store(true, Ordering::Release);
            report(Reached::Endpoint, node.home_relay());
            let opened = timeout(limits.connect, {
                let head_start = (limits.connect / 4).min(RELAY_HEAD_START);
                node.dial_reporting(address, head_start, report)
            })
            .await
            .unwrap_or_else(|_| Err(node.unanswered()))?;
            node.failed.store(false, Ordering::Release);
            Ok(IrohLink::new(node, opened))
        })
    }

    /// Dial the peer whose public key is `key` to ask for its open lobby.
    ///
    /// On a network with relays, tries `search.preferred_relay` first if it names one of them,
    /// then, if `search.other_relays`, the others in parallel, and returns the first connection
    /// that succeeds with the index of the relay it uses. A peer that refuses the connection has
    /// answered, so no other relay is tried. On [`Network::Loopback`], dials that port and
    /// returns index 0. Fails with [`LinkError::Closed`] as soon as `search.cancel` is made.
    pub fn probe(
        &self,
        identity: Identity,
        key: [u8; 32],
        search: &Search,
        limits: Limits,
    ) -> Result<(IrohLink, u8), LinkError> {
        let peer = EndpointId::from_bytes(&key)
            .map_err(|_| LinkError::Refused("This peer's key is invalid.".into()))?;
        let loopback = match self.network {
            Network::Loopback(_) => Some(host_address(&Invite { relay: 0, key }, &self.network)?),
            Network::Relays | Network::LoopbackRelays(_) | Network::RelayOnly(_) => None,
        };
        let runtime = OwnedRuntime::acquire()?;
        self.run(&runtime, identity.public_key(), limits, async {
            let node = self.node(identity, 0, &runtime).await?;
            // In a block of its own, which ends the dial's borrow of `node`.
            let (opened, relay) = {
                let dialing = async {
                    match loopback {
                        Some(address) => {
                            let opened =
                                timeout(limits.connect, dial(&node.endpoint, address, &|_| {}))
                                    .await
                                    .unwrap_or_else(|_| Err(node.unanswered()))?;
                            Ok((opened, 0))
                        }
                        None => node.dial_relays(peer, search, limits).await,
                    }
                };
                let mut dialing = pin!(dialing);
                let mut cancelled = pin!(search.cancel.cancelled());
                // The cancellation is asked first, so a search cancelled already dials nothing.
                poll_fn(|context| {
                    if cancelled.as_mut().poll(context).is_ready() {
                        return Poll::Ready(Err(LinkError::Closed));
                    }
                    dialing.as_mut().poll(context)
                })
                .await
            }?;
            Ok((IrohLink::new(node, opened), relay))
        })
    }

    /// Whether these endpoints reach others through relays. Without them an endpoint is never
    /// online, and needs no relay to be reached.
    #[must_use]
    pub fn uses_relays(&self) -> bool {
        !matches!(self.network, Network::Loopback(_))
    }

    /// The index in [`RELAYS`](crate::RELAYS) of the relay that the endpoint of `identity` is
    /// connected to. `None` when it is connected to no relay or is not bound.
    #[must_use]
    pub fn home_relay(&self, identity: &Identity) -> Option<u8> {
        self.nodes().get(&identity.public_key())?.home_relay()
    }

    /// Whether the endpoint of `identity` is bound and connected to a relay.
    #[must_use]
    pub fn is_online(&self, identity: &Identity) -> bool {
        self.nodes()
            .get(&identity.public_key())
            .is_some_and(|node| node.is_online())
    }

    fn nodes(&self) -> MutexGuard<'_, HashMap<[u8; 32], Arc<Node>>> {
        self.nodes.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Wait for `operation`, which uses the endpoint of `key`, for at most `limits.total`.
    fn run<T: Send>(
        &self,
        runtime: &OwnedRuntime,
        key: [u8; 32],
        limits: Limits,
        operation: impl Future<Output = Result<T, LinkError>> + Send,
    ) -> Result<T, LinkError> {
        wait(runtime, async {
            timeout(limits.total, operation).await.unwrap_or_else(|_| {
                Err(self.nodes().get(&key).map_or_else(
                    || LinkError::Io("Vellum's connection took too long.".into()),
                    |node| node.unanswered(),
                ))
            })
        })
    }

    /// The node of `identity`, bound now if it has none that works. `port` is the local port to
    /// bind on [`Network::Loopback`], 0 for any.
    async fn node(
        &self,
        identity: Identity,
        port: u16,
        runtime: &Arc<OwnedRuntime>,
    ) -> Result<Arc<Node>, LinkError> {
        let key = identity.public_key();
        let _binding = self.binding.lock().await;
        let unusable = {
            let mut nodes = self.nodes();
            match nodes.get(&key) {
                // One handle is the map's own, so no host, link or other operation uses it.
                Some(node)
                    if node.endpoint.is_closed()
                        || node.failed.load(Ordering::Acquire) && Arc::strong_count(node) == 1 =>
                {
                    nodes.remove(&key)
                }
                Some(node) => return Ok(Arc::clone(node)),
                None => None,
            }
        };
        if let Some(node) = unusable {
            // The relay must not have two endpoints of one key at once.
            node.shut_down().await;
        }
        let node = Node::bind(identity, &self.network, port, runtime).await?;
        self.nodes().insert(key, Arc::clone(&node));
        Ok(node)
    }
}

/// An endpoint and the accept loop that runs on it from the bind until it closes.
pub(crate) struct Node {
    endpoint: Endpoint,
    /// The network's relays, in invite order.
    relays: Vec<RelayUrl>,
    pub(crate) host: Arc<CurrentHost>,
    accepting: Mutex<Option<JoinHandle<()>>>,
    /// Whether the last attempt to connect or to host is still running or failed. The next use
    /// then binds new sockets, unless something still uses this node: a phone's sockets can die
    /// while the app is suspended.
    failed: AtomicBool,
    // Dropped last, after `Node::drop` has closed the endpoint on it.
    pub(crate) runtime: Arc<OwnedRuntime>,
}

impl Node {
    async fn bind(
        identity: Identity,
        network: &Network,
        port: u16,
        runtime: &Arc<OwnedRuntime>,
    ) -> Result<Arc<Self>, LinkError> {
        let relays = relay_urls(network)?;
        let endpoint = bind(identity, network, &relays, port).await?;
        let host = Arc::new(CurrentHost::default());
        let accepting = tokio::spawn(accept_loop(endpoint.clone(), Arc::clone(&host)));
        Ok(Arc::new(Self {
            endpoint,
            relays,
            host,
            accepting: Mutex::new(Some(accepting)),
            failed: AtomicBool::new(false),
            runtime: Arc::clone(runtime),
        }))
    }

    /// The first local port the endpoint is bound to, if it has an IP transport.
    pub(crate) fn port(&self) -> Option<u16> {
        self.endpoint
            .bound_sockets()
            .first()
            .map(std::net::SocketAddr::port)
    }

    fn is_online(&self) -> bool {
        let status = self.endpoint.home_relay_status().get();
        status.iter().any(iroh::endpoint::RelayStatus::is_connected)
    }

    fn home_relay(&self) -> Option<u8> {
        let status = self.endpoint.home_relay_status().get();
        let home = status.iter().find(|relay| relay.is_connected())?;
        self.relay_index(home.url())
    }

    fn relay_index(&self, url: &RelayUrl) -> Option<u8> {
        let index = self.relays.iter().position(|relay| relay == url)?;
        u8::try_from(index).ok()
    }

    /// Why a dial that nothing answered failed: this app is offline, or the host is.
    fn unanswered(&self) -> LinkError {
        if self.relays.is_empty() || self.is_online() {
            LinkError::Io("The Vellum host did not answer.".into())
        } else {
            LinkError::NoRelay
        }
    }

    /// [`dial`], which also reports when the endpoint reaches its home relay. A dial does not
    /// wait for that, so it could finish first: the relay is given `head_start` to be reached
    /// before the dial begins, which a connected endpoint needs none of.
    async fn dial_reporting(
        &self,
        address: EndpointAddr,
        head_start: Duration,
        report: &(dyn Fn(Reached, Option<u8>) + Sync),
    ) -> Result<Opened, LinkError> {
        let online = async {
            self.endpoint.online().await;
            report(Reached::Relay, self.home_relay());
        };
        tokio::pin!(online);
        let mut waiting = !self.relays.is_empty();
        if waiting && timeout(head_start, &mut online).await.is_ok() {
            waiting = false;
        }
        let report_dial = |reached| report(reached, self.home_relay());
        let dialed = dial(&self.endpoint, address, &report_dial);
        tokio::pin!(dialed);
        loop {
            tokio::select! {
                biased;
                () = &mut online, if waiting => waiting = false,
                opened = &mut dialed => return opened,
            }
        }
    }

    /// Dial `peer` through the preferred relay of `search`, then, if it asks for them, through
    /// the other relays in parallel. Returns the first connection to succeed and the index of the
    /// relay it uses.
    async fn dial_relays(
        &self,
        peer: EndpointId,
        search: &Search,
        limits: Limits,
    ) -> Result<(Opened, u8), LinkError> {
        let (first, rest): (Vec<_>, Vec<_>) = (0_u8..)
            .zip(&self.relays)
            .partition(|(index, _)| Some(*index) == search.preferred_relay);
        let rest = if search.other_relays {
            rest
        } else {
            Vec::new()
        };
        for relays in [first, rest] {
            // The tasks hold no `Node`, so an aborted one can't be the last to drop it.
            let mut dials = JoinSet::new();
            for (index, relay) in relays {
                let endpoint = self.endpoint.clone();
                let address = EndpointAddr::new(peer).with_relay_url(relay.clone());
                dials.spawn(async move {
                    let dialed = timeout(limits.connect, dial(&endpoint, address, &|_| {})).await;
                    (index, dialed)
                });
            }
            while let Some(joined) = dials.join_next().await {
                match joined {
                    Ok((index, Ok(Ok(opened)))) => {
                        let relay = self.relay_of(&opened).unwrap_or(index);
                        return Ok((opened, relay));
                    }
                    Ok((_, Ok(Err(refused @ LinkError::Refused(_))))) => return Err(refused),
                    Ok(_) | Err(_) => {}
                }
            }
        }
        Err(self.unanswered())
    }

    /// The index of the relay that `opened` uses. The endpoint remembers every address it has
    /// dialed a peer at, so a dial can succeed through another relay than the one it named.
    fn relay_of(&self, opened: &Opened) -> Option<u8> {
        let paths = opened.connection.paths();
        let relay_of = |path: iroh::endpoint::Path<'_>| match path.remote_addr() {
            TransportAddr::Relay(url) => self.relay_index(url),
            _ => None,
        };
        paths
            .iter()
            .find(iroh::endpoint::Path::is_selected)
            .and_then(relay_of)
            .or_else(|| paths.iter().find_map(relay_of))
    }

    /// Close the endpoint and wait for its accept loop to end, within
    /// [`RUNTIME_SHUTDOWN_TIMEOUT`].
    async fn shut_down(&self) {
        let accepting = self
            .accepting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let _ = timeout(RUNTIME_SHUTDOWN_TIMEOUT, async {
            self.endpoint.close().await;
            if let Some(accepting) = accepting {
                // The loop's handle to the endpoint keeps the sockets bound.
                let _ = accepting.await;
            }
        })
        .await;
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        if !self.endpoint.is_closed() {
            let _ = wait(&self.runtime, async {
                self.shut_down().await;
                Ok(())
            });
        }
    }
}
