use std::{
    net::{Ipv4Addr, SocketAddr},
    sync::Arc,
    time::Duration,
};

use iroh::{
    Endpoint, EndpointAddr, EndpointId,
    endpoint::{
        ConnectError, ConnectingError, Connection, ConnectionError, RecvStream, SendStream,
        TransportErrorCode,
    },
};
use tokio::sync::{Mutex, watch};
use vellum_link::{Invite, Link, LinkError, LinkSender, PeerInfo, Route, frame_length};
use vellum_net::Limits;

use crate::{
    ALPN, Endpoints, Identity, Network, OwnedRuntime, endpoints::Node, endpoints::Reached,
    io_error, relay_urls, wait,
};
use crate::{Cancel, Search};

// QUIC only makes a newly opened stream visible when its first bytes are sent.
const STREAM_MARKER: [u8; 1] = [1];
const DRAIN_TIMEOUT: Duration = Duration::from_secs(15);

pub struct IrohLink {
    receive: RecvStream,
    shared: Arc<Shared>,
}

struct Sender {
    shared: Arc<Shared>,
}

struct Shared {
    connection: Connection,
    send: Mutex<SendStream>,
    closed: watch::Sender<bool>,
    // Keeps the endpoint open while the link is, and while it sends its last frames.
    node: Arc<Node>,
}

impl IrohLink {
    /// Dial the host named by `invite` through n0's relays, within the multiplayer client's
    /// registered limits.
    pub fn connect(identity: Identity, invite: &Invite) -> Result<Self, LinkError> {
        Self::connect_with_limits(identity, invite, Limits::MULTIPLAYER)
    }

    /// Dial the host named by `invite` through n0's relays, waiting on the network at most as
    /// long as `limits` says.
    pub fn connect_with_limits(
        identity: Identity,
        invite: &Invite,
        limits: Limits,
    ) -> Result<Self, LinkError> {
        Self::connect_on(identity, invite, Network::Relays, limits)
    }

    /// Dial the host named by `invite` on `network`, waiting on the network at most as long as
    /// `limits` says. On [`Network::Loopback`] the host is at that loopback port, and the
    /// invite's `relay` byte is ignored.
    pub fn connect_on(
        identity: Identity,
        invite: &Invite,
        network: Network,
        limits: Limits,
    ) -> Result<Self, LinkError> {
        Endpoints::new(network).connect(identity, invite, limits)
    }

    /// The link over `opened`, a connection of `node`'s endpoint.
    pub(crate) fn new(node: Arc<Node>, opened: Opened) -> Self {
        Self {
            receive: opened.receive,
            shared: Arc::new(Shared {
                connection: opened.connection,
                send: Mutex::new(opened.send),
                closed: watch::Sender::new(false),
                node,
            }),
        }
    }
}

/// Where a guest on `network` dials the host named by `invite`.
pub(crate) fn host_address(invite: &Invite, network: &Network) -> Result<EndpointAddr, LinkError> {
    let key = EndpointId::from_bytes(&invite.key)
        .map_err(|_| LinkError::Refused("This invite's key is invalid.".into()))?;
    let address = EndpointAddr::new(key);
    if let Network::Loopback(port) = network {
        return Ok(address.with_ip_addr(SocketAddr::from((Ipv4Addr::LOCALHOST, *port))));
    }
    let relays = relay_urls(network)?;
    let relay = relays.get(usize::from(invite.relay)).ok_or_else(|| {
        LinkError::Refused("This invite names a relay this version of Vellum doesn't know.".into())
    })?;
    Ok(address.with_relay_url(relay.clone()))
}

/// Dial `address` on `endpoint`, open the bidirectional stream and write its marker.
pub(crate) async fn dial(
    endpoint: &Endpoint,
    address: EndpointAddr,
    report: &(dyn Fn(Reached) + Sync),
) -> Result<Opened, LinkError> {
    let connection = endpoint
        .connect(address, ALPN)
        .await
        .map_err(|error| connect_error(&error))?;
    report(Reached::Dial);
    let (mut send, receive) = connection.open_bi().await.map_err(io_error)?;
    send.write_all(&STREAM_MARKER).await.map_err(io_error)?;
    report(Reached::Stream);
    Ok(Opened {
        connection,
        send,
        receive,
    })
}

/// A peer whose app is running and has no room open refuses the connection.
fn connect_error(error: &ConnectError) -> LinkError {
    match error {
        ConnectError::Connecting {
            source:
                ConnectingError::ConnectionError {
                    source: ConnectionError::ConnectionClosed(close),
                    ..
                },
            ..
        } if close.error_code == TransportErrorCode::CONNECTION_REFUSED => {
            LinkError::Refused("The Vellum host has no room open.".into())
        }
        _ => io_error(error),
    }
}

/// [`Endpoints::probe`] of every relay, from an endpoint on `network` that nothing else shares.
pub fn probe_peer(
    identity: Identity,
    key: [u8; 32],
    preferred_relay: Option<u8>,
    network: Network,
    limits: Limits,
) -> Result<(IrohLink, u8), LinkError> {
    let search = Search {
        preferred_relay,
        other_relays: true,
        cancel: Cancel::default(),
    };
    Endpoints::new(network).probe(identity, key, &search, limits)
}

/// A connection and its one stream, after the stream marker.
pub(crate) struct Opened {
    pub(crate) connection: Connection,
    send: SendStream,
    receive: RecvStream,
}

impl Opened {
    /// Read the stream marker, which makes the guest's `open_bi` visible to this side.
    pub(crate) async fn read_marker(
        connection: Connection,
        send: SendStream,
        mut receive: RecvStream,
    ) -> Result<Self, LinkError> {
        let mut marker = [0];
        receive.read_exact(&mut marker).await.map_err(io_error)?;
        if marker != STREAM_MARKER {
            return Err(LinkError::Refused(
                "The guest opened an invalid Vellum stream.".into(),
            ));
        }
        Ok(Self {
            connection,
            send,
            receive,
        })
    }
}

impl Drop for IrohLink {
    fn drop(&mut self) {
        self.shared.close();
    }
}

impl Link for IrohLink {
    fn send(&mut self, frame: &[u8]) -> Result<(), LinkError> {
        self.shared.send(frame)
    }

    fn receive(&mut self) -> Result<Vec<u8>, LinkError> {
        let result = wait(self.shared.runtime(), async {
            let mut closed = self.shared.closed.subscribe();
            tokio::select! {
                biased;
                _ = closed.wait_for(|closed| *closed) => Err(LinkError::Closed),
                result = read_frame(&mut self.receive) => result,
            }
        });
        if result.is_err() {
            self.shared.abort();
        }
        result
    }

    fn peer(&self) -> PeerInfo {
        let paths = self.shared.connection.paths();
        let selected = paths.iter().find(iroh::endpoint::Path::is_selected);
        PeerInfo {
            name: self.shared.connection.remote_id().to_string(),
            route: if selected
                .as_ref()
                .is_some_and(iroh::endpoint::Path::is_relay)
            {
                Route::Relayed
            } else {
                Route::Direct
            },
            round_trip: selected.map(|path| path.rtt()),
            key: Some(*self.shared.connection.remote_id().as_bytes()),
        }
    }

    fn try_clone_sender(&self) -> Result<Box<dyn LinkSender>, LinkError> {
        Ok(Box::new(Sender {
            shared: Arc::clone(&self.shared),
        }))
    }
}

impl Shared {
    fn runtime(&self) -> &OwnedRuntime {
        &self.node.runtime
    }

    fn send(&self, frame: &[u8]) -> Result<(), LinkError> {
        let header = frame_length(frame.len())?.to_be_bytes();
        let result = wait(self.runtime(), async {
            let mut closed = self.closed.subscribe();
            tokio::select! {
                biased;
                _ = closed.wait_for(|closed| *closed) => Err(LinkError::Closed),
                result = async {
                    let mut send = self.send.lock().await;
                    send.write_all(&header).await.map_err(|_| LinkError::Closed)?;
                    send.write_all(frame).await.map_err(|_| LinkError::Closed)
                } => result,
            }
        });
        if result.is_err() {
            self.abort();
        }
        result
    }

    fn mark_closed(&self) -> bool {
        self.closed
            .send_if_modified(|closed| !std::mem::replace(closed, true))
    }

    fn abort(&self) {
        if self.mark_closed() {
            self.connection.close(0u8.into(), b"");
        }
    }

    fn close(self: &Arc<Self>) {
        if self.mark_closed() {
            let shared = Arc::clone(self);
            self.runtime().runtime().spawn(async move {
                // Close with a stream FIN so queued frames, including the last
                // message, can reach the peer before the connection closes.
                let mut send = shared.send.lock().await;
                let _ = send.finish();
                drop(send);
                let _ = tokio::time::timeout(DRAIN_TIMEOUT, shared.connection.closed()).await;
                shared.connection.close(0u8.into(), b"");
                // Dropping the last handle to the node closes the endpoint and waits for the
                // runtime to stop, which this task's thread belongs to.
                if let Some(shared) = Arc::into_inner(shared) {
                    let _ = std::thread::Builder::new()
                        .name("iroh-close".into())
                        .spawn(move || drop(shared));
                }
            });
        }
    }
}

impl LinkSender for Sender {
    fn send(&mut self, frame: &[u8]) -> Result<(), LinkError> {
        self.shared.send(frame)
    }

    fn close(&self) -> Result<(), LinkError> {
        self.shared.close();
        Ok(())
    }
}

async fn read_frame(receive: &mut RecvStream) -> Result<Vec<u8>, LinkError> {
    let mut header = [0; 4];
    receive
        .read_exact(&mut header)
        .await
        .map_err(|_| LinkError::Closed)?;
    let length = u32::from_be_bytes(header) as usize;
    frame_length(length)?;
    let mut frame = vec![0; length];
    receive
        .read_exact(&mut frame)
        .await
        .map_err(|_| LinkError::Closed)?;
    Ok(frame)
}
