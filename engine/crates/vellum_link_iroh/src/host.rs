//! The room side of the link: the host that is accepting on an endpoint, and the loop that hands
//! it the connections the endpoint receives.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use iroh::{
    Endpoint,
    endpoint::{Connection, Incoming, WeakConnectionHandle},
};
use tokio::sync::{mpsc, watch};
use vellum_link::{Invite, LinkError};
use vellum_net::Limits;

use crate::{
    Endpoints, Identity, IrohLink, Network, endpoints::Node, io_error, transport::Opened, wait,
};

/// A host, which accepts guests' connections on an endpoint that joins and searches also use.
///
/// Each incoming connection has a handshake task, which waits up to `limits.read` for the guest
/// to finish QUIC, open its stream and send the stream marker. Finished handshakes reach
/// [`IrohHost::accept`] through a channel, so a peer that connects and never opens a stream
/// delays only its own handshake, not other guests'.
///
/// Dropping the last clone stops accepting and leaves the accepted links open.
/// [`IrohHost::close`] closes them too.
#[derive(Clone)]
pub struct IrohHost {
    room: Arc<Room>,
}

struct Room {
    accepting: Arc<Accepting>,
    accepted: tokio::sync::Mutex<mpsc::UnboundedReceiver<Handshake>>,
    node: Arc<Node>,
}

/// The outcome of one incoming connection's handshake: its connection and stream once the
/// guest has sent the stream marker, or why it failed.
type Handshake = Result<Opened, LinkError>;

impl IrohHost {
    /// Open an endpoint on n0's relays within the multiplayer client's registered limits, and
    /// return it with the invite that reaches it.
    pub fn open(identity: Identity) -> Result<(Self, Invite), LinkError> {
        Self::open_on(identity, Network::Relays, Limits::MULTIPLAYER)
    }

    /// Open an endpoint on `network` that nothing else shares, waiting on the network at most as
    /// long as `limits` says. On [`Network::Loopback`] the invite's `relay` byte is 0 and means
    /// nothing.
    pub fn open_on(
        identity: Identity,
        network: Network,
        limits: Limits,
    ) -> Result<(Self, Invite), LinkError> {
        Endpoints::new(network).host(identity, limits)
    }

    /// Start accepting on `node`, in place of the host that was. A host whose `number` is lower
    /// than the current one's starts closed: two rooms opened while the app is offline both wait
    /// for the relay, and the older can be the last to reach it.
    pub(crate) fn start(node: Arc<Node>, number: u64, limits: Limits) -> Self {
        let (handshakes, accepted) = mpsc::unbounded_channel();
        let accepting = Arc::new(Accepting {
            number,
            handshakes,
            limits,
            closed: watch::Sender::new(false),
            connections: Mutex::default(),
        });
        {
            let mut current = node.host.lock();
            if current.as_ref().is_some_and(|host| host.number > number) {
                accepting.closed.send_replace(true);
            } else {
                *current = Some(Arc::clone(&accepting));
            }
        }
        Self {
            room: Arc::new(Room {
                accepting,
                accepted: tokio::sync::Mutex::new(accepted),
                node,
            }),
        }
    }

    /// The local port the endpoint is bound to, which a guest on [`Network::Loopback`] dials.
    #[must_use]
    pub fn port(&self) -> Option<u16> {
        self.room.node.port()
    }

    /// Stop accepting, and close the connections this host accepted. A waiting
    /// [`IrohHost::accept`] fails at once. The endpoint stays open while anything else uses it,
    /// and a host that has replaced this one keeps accepting.
    pub fn close(self) -> Result<(), LinkError> {
        self.room.stop();
        for connection in self.room.accepting.connections().drain(..) {
            if let Some(connection) = connection.upgrade() {
                connection.close(0u8.into(), b"");
            }
        }
        Ok(())
    }

    /// Wait for the next guest whose handshake has finished. Each guest must open its stream
    /// within the read limit, and handshakes run side by side, so a slow one holds back no
    /// other. Fails with `LinkError::Closed` once the host has closed.
    pub fn accept(&self) -> Result<IrohLink, LinkError> {
        let room = &self.room;
        let opened = wait(&room.node.runtime, async {
            let mut closed = room.accepting.closed.subscribe();
            tokio::select! {
                biased;
                _ = closed.wait_for(|closed| *closed) => Err(LinkError::Closed),
                handshake = async { room.accepted.lock().await.recv().await } => {
                    handshake.unwrap_or(Err(LinkError::Closed))
                }
            }
        })?;
        Ok(IrohLink::new(Arc::clone(&room.node), opened))
    }
}

impl Room {
    fn stop(&self) {
        self.accepting.closed.send_replace(true);
        let mut current = self.node.host.lock();
        // A replaced room closes on another thread, after the room that replaced it has opened.
        if current
            .as_ref()
            .is_some_and(|host| Arc::ptr_eq(host, &self.accepting))
        {
            *current = None;
        }
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        self.stop();
    }
}

/// The host that receives an endpoint's incoming connections, or `None` while the app has no
/// room open.
#[derive(Default)]
pub(crate) struct CurrentHost(Mutex<Option<Arc<Accepting>>>);

impl CurrentHost {
    fn lock(&self) -> MutexGuard<'_, Option<Arc<Accepting>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// What the accept loop and the handshake tasks need of a host. It holds no [`Node`], which
/// must not be dropped by a task on its own runtime.
struct Accepting {
    /// The place of this host in the order in which hosts were asked for.
    number: u64,
    handshakes: mpsc::UnboundedSender<Handshake>,
    limits: Limits,
    closed: watch::Sender<bool>,
    /// The connections this host accepted, for [`IrohHost::close`]. They are weak because a
    /// connection that its link or handshake drops must close.
    connections: Mutex<Vec<WeakConnectionHandle>>,
}

impl Accepting {
    fn connections(&self) -> MutexGuard<'_, Vec<WeakConnectionHandle>> {
        self.connections
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// List `connection` for [`IrohHost::close`], unless the host has closed already.
    fn admit(&self, connection: &Connection) -> Result<(), LinkError> {
        let mut connections = self.connections();
        // `close` sets `closed` before it takes the list, so it can't miss this connection.
        if *self.closed.borrow() {
            return Err(LinkError::Closed);
        }
        connections.retain(|earlier| earlier.upgrade().is_some());
        connections.push(connection.weak_handle());
        Ok(())
    }

    /// Finish QUIC with `incoming` and read the stream marker of the stream the guest opens.
    async fn handshake(&self, incoming: Incoming) -> Handshake {
        let connection = incoming.await.map_err(io_error)?;
        self.admit(&connection)?;
        let (send, receive) = connection.accept_bi().await.map_err(io_error)?;
        Opened::read_marker(connection, send, receive).await
    }

    async fn receive(self: Arc<Self>, incoming: Incoming) {
        let mut closed = self.closed.subscribe();
        let handshake = tokio::select! {
            biased;
            _ = closed.wait_for(|closed| *closed) => return,
            handshake = tokio::time::timeout(self.limits.read, self.handshake(incoming)) => {
                handshake.unwrap_or_else(|_| {
                    Err(LinkError::Refused(
                        "The guest did not open a Vellum stream.".into(),
                    ))
                })
            }
        };
        // A send fails only once the host is gone, which drops the connection.
        let _ = self.handshakes.send(handshake);
    }
}

/// Hands each connection `endpoint` receives to the host of the moment, in a task of its own,
/// until the endpoint closes. Refuses it at once when there is no host, so that the guest does
/// not wait out its connect limit.
pub(crate) async fn accept_loop(endpoint: Endpoint, host: Arc<CurrentHost>) {
    while let Some(incoming) = endpoint.accept().await {
        let current = host.lock().clone();
        match current {
            Some(accepting) => {
                tokio::spawn(accepting.receive(incoming));
            }
            None => incoming.refuse(),
        }
    }
    if let Some(accepting) = host.lock().take() {
        accepting.closed.send_replace(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two rooms opened while the app is offline wait for the relay together. No caller can choose
    /// which of them reaches it first, so this starts the older host late itself.
    #[test]
    fn an_older_host_that_starts_late_leaves_the_newer_one_accepting() {
        let limits = Limits::new(30, 30, 60);
        let directory = tempfile::tempdir().unwrap();
        let identity = |name| Identity::open(directory.path().join(name)).unwrap();
        let (newer, invite) =
            IrohHost::open_on(identity("host.key"), Network::Loopback(0), limits).unwrap();
        let older = IrohHost::start(Arc::clone(&newer.room.node), 0, limits);
        assert_eq!(older.accept().map(|_| ()), Err(LinkError::Closed));
        older.close().unwrap();

        let network = Network::Loopback(newer.port().unwrap());
        let _guest = IrohLink::connect_on(identity("guest.key"), &invite, network, limits)
            .expect("the newer host answers");
        newer.accept().unwrap();
    }
}
