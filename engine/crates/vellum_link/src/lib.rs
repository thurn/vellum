//! Ordered, bidirectional frame transport between two apps in a multiplayer game.
//!
//! A [`Link`] carries whole frames of bytes in order. [`wire`] turns a caller's message type
//! into compressed JSON frames, and [`Connection`] runs a link on its own threads and answers
//! heartbeats. [`Invite`] is the code a host shares so that a guest can reach it. The transport
//! that crosses the internet lives in another crate; [`MemoryLink`] joins two ends in one
//! process for tests.

mod connection;
mod invite;
pub mod memory;
pub mod wire;

pub use connection::{
    Beat, Connection, HANDSHAKE_TIMEOUT, MISSED_PINGS, Outbox, PING_INTERVAL, Pings,
};
pub use invite::{INVITE_LINK, INVITE_SCHEME, Invite};
pub use memory::MemoryLink;

use std::{fmt, time::Duration};

/// Maximum size of the payload in a length-prefixed frame.
pub const MAX_FRAME_SIZE: usize = 8 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkError {
    Closed,
    /// The app reached no relay, so it is offline as far as a dial can tell.
    NoRelay,
    Refused(String),
    Io(String),
}

impl fmt::Display for LinkError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Closed => formatter.write_str("The connection closed."),
            Self::NoRelay => formatter.write_str("Vellum could not reach a relay."),
            Self::Refused(reason) | Self::Io(reason) => formatter.write_str(reason),
        }
    }
}

impl std::error::Error for LinkError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeerInfo {
    pub name: String,
    pub route: Route,
    pub round_trip: Option<Duration>,
    /// The peer's endpoint key, which the transport has authenticated, or `None` when the
    /// transport has none (a [`MemoryLink`] not given one).
    pub key: Option<[u8; 32]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Memory,
    Local,
    Direct,
    Relayed,
}

/// One end of an ordered, reliable connection. Dropping the end closes it.
///
/// Keep the link on the thread that receives frames. A send handle can send
/// frames or close the connection while that thread is blocked in
/// [`Link::receive`]. Sends made through the link and its handles are serialized
/// as whole frames. Dropping a send handle leaves the link open.
pub trait Link: Send {
    fn send(&mut self, frame: &[u8]) -> Result<(), LinkError>;
    fn receive(&mut self) -> Result<Vec<u8>, LinkError>;
    fn peer(&self) -> PeerInfo;
    fn try_clone_sender(&self) -> Result<Box<dyn LinkSender>, LinkError>;
}

pub trait LinkSender: Send {
    fn send(&mut self, frame: &[u8]) -> Result<(), LinkError>;

    /// Close both directions and unblock a receiver waiting for a frame.
    fn close(&self) -> Result<(), LinkError>;
}

/// The length of a frame as its 4-byte prefix, or a refusal when it is over
/// [`MAX_FRAME_SIZE`]. A transport that writes length prefixes calls this before writing.
pub fn frame_length(length: usize) -> Result<u32, LinkError> {
    if length > MAX_FRAME_SIZE {
        return Err(LinkError::Refused("The frame exceeds 8 MiB.".into()));
    }
    Ok(length as u32)
}

impl Link for Box<dyn Link> {
    fn send(&mut self, frame: &[u8]) -> Result<(), LinkError> {
        (**self).send(frame)
    }

    fn receive(&mut self) -> Result<Vec<u8>, LinkError> {
        (**self).receive()
    }

    fn peer(&self) -> PeerInfo {
        (**self).peer()
    }

    fn try_clone_sender(&self) -> Result<Box<dyn LinkSender>, LinkError> {
        (**self).try_clone_sender()
    }
}
