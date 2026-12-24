//! A link run on its own reader and writer threads, carrying one message type, with
//! heartbeats.
//!
//! A [`Connection`] sends a ping every [`PING_INTERVAL`], answers the peer's pings, and counts
//! the link as dropped when [`MISSED_PINGS`] pings in a row go unanswered. Heartbeats are
//! variants of the caller's own message type, which [`Pings`] names, so they share the frames'
//! order and limits with every other message.

use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

use serde::{Serialize, de::DeserializeOwned};
use vellum_threads::{Handle, spawn_named};

use crate::{
    Link, LinkError, LinkSender, PeerInfo, Route,
    wire::{decode, encode_frame},
};

/// What [`Connection::watch_route`] is given.
type RouteWatcher = Box<dyn FnMut(Route) + Send>;

/// What a [`Connection`] calls as it receives.
#[derive(Default)]
struct Watchers {
    /// The route last seen, and what [`Connection::watch_route`] calls when it changes.
    routed: Option<(Route, RouteWatcher)>,
    /// What [`Connection::watch_round_trip`] calls after each measurement.
    measured: Option<Box<dyn FnMut(PeerInfo) + Send>>,
}

/// How long a side waits for the peer's first message, and for a final frame to be written.
pub const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(15);
/// How often each side pings the other.
pub const PING_INTERVAL: Duration = Duration::from_secs(5);
/// How many pings in a row may go unanswered before the link counts as dropped.
pub const MISSED_PINGS: usize = 3;

type Closer = Arc<Mutex<Box<dyn LinkSender>>>;
type Incoming = Result<(Vec<u8>, PeerInfo), LinkError>;

/// A heartbeat, as [`Pings::read`] finds it in a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Beat {
    Ping(u64),
    Pong(u64),
}

/// Which variants of the message type `M` are heartbeats. The caller's protocol defines them,
/// so this crate needs no dependency on it.
pub struct Pings<M> {
    pub ping: fn(u64) -> M,
    pub pong: fn(u64) -> M,
    /// The heartbeat `message` is, or `None` for any other message.
    pub read: fn(&M) -> Option<Beat>,
}

impl<M> Clone for Pings<M> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<M> Copy for Pings<M> {}

struct Outgoing {
    frame: Vec<u8>,
    finished: Option<mpsc::SyncSender<Result<(), LinkError>>>,
}

/// Sends messages on a [`Connection`] from any thread, in order with its heartbeats.
pub struct Outbox<M> {
    queue: Arc<Mutex<Option<mpsc::SyncSender<Outgoing>>>>,
    closer: Closer,
    peer: Arc<Mutex<PeerInfo>>,
    finishing: Arc<AtomicBool>,
    message: std::marker::PhantomData<fn(&M)>,
}

impl<M> Clone for Outbox<M> {
    fn clone(&self) -> Self {
        Self {
            queue: Arc::clone(&self.queue),
            closer: Arc::clone(&self.closer),
            peer: Arc::clone(&self.peer),
            finishing: Arc::clone(&self.finishing),
            message: std::marker::PhantomData,
        }
    }
}

impl<M: Serialize> Outbox<M> {
    /// Queue `message`. A message over the wire's limits is refused and the link stays open.
    /// When the queue is full, because the peer has stopped reading, the link closes.
    pub fn send(&self, message: &M) -> Result<(), LinkError> {
        let frame = encode_frame(message)?;
        let result = self
            .queue
            .lock()
            .map_err(|_| LinkError::Closed)?
            .as_ref()
            .ok_or(LinkError::Closed)?
            .try_send(Outgoing {
                frame,
                finished: None,
            });
        if result.is_err() {
            self.close();
            return Err(LinkError::Closed);
        }
        Ok(())
    }

    /// Send `message` as the last frame and then close the link, waiting up to
    /// [`HANDSHAKE_TIMEOUT`] for it to be written. Closing at once could discard the frame,
    /// such as a refusal.
    pub fn finish(&self, message: &M) -> Result<(), LinkError> {
        let frame = encode_frame(message)?;
        let (finished, completion) = mpsc::sync_channel(1);
        let queue = {
            let mut queue = self.queue.lock().map_err(|_| LinkError::Closed)?;
            let queue = queue.take().ok_or(LinkError::Closed)?;
            self.finishing.store(true, Ordering::Release);
            queue
        };
        if queue
            .try_send(Outgoing {
                frame,
                finished: Some(finished),
            })
            .is_err()
        {
            self.close();
            return Err(LinkError::Closed);
        }
        if let Ok(result) = completion.recv_timeout(HANDSHAKE_TIMEOUT) {
            result
        } else {
            self.close();
            Err(LinkError::Closed)
        }
    }
}

impl<M> Outbox<M> {
    fn is_finishing(&self) -> bool {
        self.finishing.load(Ordering::Acquire)
    }

    /// Close both directions at once, discarding frames not yet written.
    pub fn close(&self) {
        self.queue
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take();
        close(&self.closer);
    }

    /// The peer as the transport last reported it, with the round trip the heartbeats measured.
    pub fn peer(&self) -> PeerInfo {
        self.peer
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

fn close(closer: &Closer) {
    let _ = closer
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .close();
}

/// One link carrying messages of type `M`. Keep it on the thread that receives; send from
/// other threads through [`Connection::outbox`]. Dropping it closes the link and joins its
/// threads.
pub struct Connection<M> {
    outbox: Outbox<M>,
    pings: Pings<M>,
    heartbeat: Heartbeat,
    /// Boxed, so that the results and events that hold a connection stay small.
    watchers: Box<Watchers>,
    inbox: Option<mpsc::Receiver<Incoming>>,
    writer: Option<Handle<()>>,
    reader: Option<Handle<()>>,
}

impl<M: Serialize + DeserializeOwned> Connection<M> {
    /// Start the link's reader and writer threads. The first ping goes out one
    /// `ping_interval` after this, during [`Connection::receive`] ([`PING_INTERVAL`] outside
    /// tests).
    pub fn new(
        mut link: impl Link + 'static,
        pings: Pings<M>,
        ping_interval: Duration,
    ) -> Result<Self, LinkError> {
        let closer = Arc::new(Mutex::new(link.try_clone_sender()?));
        let mut writer = link.try_clone_sender()?;
        let peer = Arc::new(Mutex::new(link.peer()));
        let (incoming, inbox) = mpsc::sync_channel(1);
        let (queue, outgoing) = mpsc::sync_channel::<Outgoing>(32);
        // A separate writer lets the protocol close a transport that has
        // stopped reading while a write is blocked.
        let writer_closer = Arc::clone(&closer);
        let writer_thread = spawn_named("vellum-link-writer", move || {
            for next in outgoing {
                let result = writer.send(&next.frame);
                if let Some(finished) = next.finished {
                    let _ = finished.send(result);
                    break;
                }
                if result.is_err() {
                    break;
                }
            }
            close(&writer_closer);
        });
        let reader_thread = spawn_named("vellum-link-reader", move || {
            loop {
                let result = link.receive().map(|frame| (frame, link.peer()));
                let failed = result.is_err();
                if incoming.send(result).is_err() || failed {
                    break;
                }
            }
        });
        Ok(Self {
            outbox: Outbox {
                queue: Arc::new(Mutex::new(Some(queue))),
                closer,
                peer,
                finishing: Arc::new(AtomicBool::new(false)),
                message: std::marker::PhantomData,
            },
            pings,
            heartbeat: Heartbeat::new(ping_interval),
            watchers: Box::default(),
            inbox: Some(inbox),
            writer: Some(writer_thread),
            reader: Some(reader_thread),
        })
    }

    /// A handle that sends on this link from any thread.
    pub fn outbox(&self) -> Outbox<M> {
        self.outbox.clone()
    }

    pub fn peer(&self) -> PeerInfo {
        self.outbox.peer()
    }

    /// Calls `changed` from [`Connection::receive`] when the transport's route is no longer
    /// the one it is now, or the one of the last call. A heartbeat is enough to show it.
    pub fn watch_route(&mut self, changed: impl FnMut(Route) + Send + 'static) {
        self.watchers.routed = Some((self.peer().route, Box::new(changed)));
    }

    /// Calls `measured` from [`Connection::receive`] with the peer after each round trip that a
    /// heartbeat measures, in place of any earlier watcher.
    pub fn watch_round_trip(&mut self, measured: impl FnMut(PeerInfo) + Send + 'static) {
        self.watchers.measured = Some(Box::new(measured));
    }

    /// The next message, or `None` when none arrives within `timeout`. Sends no pings and
    /// passes heartbeats through: for the first message of a handshake, before heartbeats
    /// start. A malformed frame is `LinkError::Refused`.
    pub fn receive_timeout(&self, timeout: Duration) -> Result<Option<M>, LinkError> {
        let inbox = self.inbox.as_ref().ok_or(LinkError::Closed)?;
        let (frame, peer) = match inbox.recv_timeout(timeout) {
            Ok(result) => result?,
            Err(mpsc::RecvTimeoutError::Timeout) => return Ok(None),
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err(LinkError::Closed),
        };
        let mut current = self.outbox.peer.lock().map_err(|_| LinkError::Closed)?;
        current.route = peer.route;
        current.round_trip = current.round_trip.or(peer.round_trip);
        drop(current);
        decode(&frame).map(Some)
    }

    /// The next message that is not a heartbeat. Meanwhile it pings the peer, answers the
    /// peer's pings and measures the round trip. It fails with `LinkError::Closed` when the link
    /// closes or [`MISSED_PINGS`] pings go unanswered, and with `LinkError::Refused` on a
    /// malformed frame.
    pub fn receive(&mut self) -> Result<M, LinkError> {
        loop {
            if self.outbox.is_finishing() {
                // The writer closes the transport after it sends the final frame.
                self.receive_timeout(HANDSHAKE_TIMEOUT)?
                    .ok_or(LinkError::Closed)?;
                continue;
            }
            if let Some(n) = self.heartbeat.tick(Instant::now())? {
                self.send_heartbeat(&(self.pings.ping)(n))?;
            }
            let Some(message) = self.receive_timeout(self.heartbeat.wait(Instant::now()))? else {
                continue;
            };
            let route = self.peer().route;
            if let Some((last, changed)) = &mut self.watchers.routed
                && *last != route
            {
                *last = route;
                changed(route);
            }
            match (self.pings.read)(&message) {
                Some(Beat::Ping(n)) => self.send_heartbeat(&(self.pings.pong)(n))?,
                Some(Beat::Pong(n)) => {
                    if let Some(round_trip) = self.heartbeat.answered(n, Instant::now()) {
                        self.outbox
                            .peer
                            .lock()
                            .map_err(|_| LinkError::Closed)?
                            .round_trip = Some(round_trip);
                        let peer = self.peer();
                        if let Some(measured) = &mut self.watchers.measured {
                            measured(peer);
                        }
                    }
                }
                None => return Ok(message),
            }
        }
    }

    fn send_heartbeat(&self, message: &M) -> Result<(), LinkError> {
        match self.outbox.send(message) {
            Err(LinkError::Closed) if self.outbox.is_finishing() => Ok(()),
            result => result,
        }
    }
}

impl<M> Drop for Connection<M> {
    fn drop(&mut self) {
        // Drop the inbox before joining so the reader cannot block on a full channel.
        self.inbox.take();
        // When another thread is sending a final frame, that writer owns
        // closure. The final send also closes the transport on timeout.
        if !self.outbox.is_finishing() {
            self.outbox.close();
        }
        // Join the writer first so any final-frame close has woken the reader.
        if let Some(writer) = self.writer.take() {
            let _ = writer.join();
        }
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
    }
}

struct Heartbeat {
    interval: Duration,
    next_ping: Instant,
    next_number: u64,
    pending: VecDeque<(u64, Instant)>,
}

impl Heartbeat {
    fn new(interval: Duration) -> Self {
        Self {
            interval,
            next_ping: Instant::now() + interval,
            next_number: 0,
            pending: VecDeque::new(),
        }
    }

    /// The number of the ping to send now, if one is due.
    fn tick(&mut self, now: Instant) -> Result<Option<u64>, LinkError> {
        if now < self.next_ping {
            return Ok(None);
        }
        if self.pending.len() == MISSED_PINGS {
            return Err(LinkError::Closed);
        }
        let n = self.next_number;
        self.next_number += 1;
        self.pending.push_back((n, now));
        self.next_ping = now + self.interval;
        Ok(Some(n))
    }

    fn wait(&self, now: Instant) -> Duration {
        self.next_ping.saturating_duration_since(now)
    }

    fn answered(&mut self, n: u64, now: Instant) -> Option<Duration> {
        let position = self.pending.iter().position(|&(number, _)| number == n)?;
        let (_, sent) = self.pending[position];
        self.pending.drain(..=position);
        Some(now.duration_since(sent))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heartbeat_measures_replies_and_expires_after_three_misses() {
        let interval = Duration::from_secs(5);
        let mut heartbeat = Heartbeat::new(interval);
        let first_tick = heartbeat.next_ping;
        assert_eq!(heartbeat.tick(first_tick), Ok(Some(0)));
        let latency = Duration::from_millis(20);
        assert_eq!(heartbeat.answered(1, first_tick + latency), None);
        assert_eq!(heartbeat.answered(0, first_tick + latency), Some(latency));
        assert_eq!(heartbeat.answered(0, first_tick + latency), None);
        for n in 1..=3 {
            assert_eq!(
                heartbeat.tick(first_tick + interval * n),
                Ok(Some(u64::from(n)))
            );
        }
        assert_eq!(
            heartbeat.tick(first_tick + interval * 4),
            Err(LinkError::Closed)
        );
    }
}
