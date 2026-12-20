//! Background lobby discovery over past multiplayer peers (`peers.json`).
//!
//! While the player watches for open lobbies (`SessionCommand::WatchLobbies(true)`), a
//! background thread probes every peer in `<data>/multiplayer/peers.json` with bounded
//! concurrency, emits [`Input::Lobbies`] after the initial sweep and whenever the list of open
//! lobbies changes, updates any newly discovered relay index in `peers.json`, and re-polls
//! every [`POLL_INTERVAL`] until stopped or dropped.

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use app_client::Input;
use vellum_host::{Handle, Inbox, spawn_named};
use vellum_link::{Connection, Invite, Link, LinkError, PING_INTERVAL};
use vellum_protocol::multiplayer::{LobbyOffer, Message};

use super::guest::PINGS;
use super::peers::{Peer, Peers};

/// How often the watcher re-probes peers while active.
pub const POLL_INTERVAL: Duration = Duration::from_secs(8);

/// How long a single probe waits for the host's `Message::Lobby` reply (`Limits::PROBE.read`).
pub const PROBE_READ_TIMEOUT: Duration = Duration::from_secs(3);

/// The most peers probed at the same time in one sweep.
pub const MAX_CONCURRENCY: usize = 8;

/// The outcome of dialing a peer to probe for an open lobby: the opened link and the relay
/// index that reached it.
pub type ProbeResult = Result<(Box<dyn Link>, u8), LinkError>;

/// Dials the peer whose public key is `key`, preferring `preferred_relay` when given, and
/// returns the opened link together with the relay index that reached it.
pub type Probe = Arc<dyn Fn([u8; 32], Option<u8>) -> ProbeResult + Send + Sync>;

/// Manages the background lobby watcher for a `Live` session.
pub(crate) struct Discovery {
    probe: Option<Probe>,
    active: Option<Watcher>,
    /// Stopped watchers whose background thread may still be finishing an in-flight probe,
    /// joined on [`Self::end`] so no threads leak when the session shuts down.
    stopping: Vec<Handle<()>>,
    poll_interval: Duration,
    read_timeout: Duration,
}

impl Default for Discovery {
    fn default() -> Self {
        Self {
            probe: None,
            active: None,
            stopping: Vec::new(),
            poll_interval: POLL_INTERVAL,
            read_timeout: PROBE_READ_TIMEOUT,
        }
    }
}

struct Watcher {
    signal: Arc<Signal>,
    thread: Option<Handle<()>>,
}

struct Signal {
    stopped: AtomicBool,
    wake_count: Mutex<u64>,
    wake: Condvar,
}

impl Signal {
    fn new() -> Self {
        Self {
            stopped: AtomicBool::new(false),
            wake_count: Mutex::new(0),
            wake: Condvar::new(),
        }
    }

    fn stop(&self) {
        self.stopped.store(true, Ordering::Release);
        let _guard = self
            .wake_count
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        self.wake.notify_all();
    }

    fn poke(&self) {
        let mut count = self
            .wake_count
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        *count = count.wrapping_add(1);
        self.wake.notify_all();
    }
}

impl Discovery {
    /// Installs the probe connector used to dial past peers.
    pub(crate) fn set_probe(
        &mut self,
        probe: impl Fn([u8; 32], Option<u8>) -> Result<(Box<dyn Link>, u8), LinkError>
        + Send
        + Sync
        + 'static,
    ) {
        self.probe = Some(Arc::new(probe));
    }

    /// Starts watching for open lobbies, or wakes the active watcher to run a sweep now.
    pub(crate) fn start(&mut self, data: Option<&Path>, inbox: &Inbox) {
        self.reap_stopping();
        if let Some(watcher) = &self.active {
            watcher.signal.poke();
            return;
        }
        let Some(probe) = self.probe.clone() else {
            return;
        };
        let Some(data) = data.map(Path::to_owned) else {
            inbox.send(Input::Lobbies(Vec::new()));
            return;
        };
        let signal = Arc::new(Signal::new());
        let run_signal = Arc::clone(&signal);
        let inbox = inbox.clone();
        let poll_interval = self.poll_interval;
        let read_timeout = self.read_timeout;
        let thread = spawn_named("lobby-discovery", move || {
            watch_loop(
                &probe,
                &data,
                &inbox,
                &run_signal,
                poll_interval,
                read_timeout,
            );
        });
        self.active = Some(Watcher {
            signal,
            thread: Some(thread),
        });
    }

    /// Stops watching immediately without blocking on any in-flight probe.
    pub(crate) fn stop(&mut self) {
        if let Some(mut watcher) = self.active.take() {
            watcher.signal.stop();
            if let Some(handle) = watcher.thread.take() {
                self.stopping.push(handle);
            }
        }
        self.reap_stopping();
    }

    /// Stops watching and waits for every watcher thread to exit.
    pub(crate) fn end(&mut self) {
        self.stop();
        for handle in self.stopping.drain(..) {
            let _ = handle.join();
        }
    }

    fn reap_stopping(&mut self) {
        let mut remaining = Vec::new();
        for handle in self.stopping.drain(..) {
            if handle.is_finished() {
                let _ = handle.join();
            } else {
                remaining.push(handle);
            }
        }
        self.stopping = remaining;
    }
}

impl Drop for Discovery {
    fn drop(&mut self) {
        self.end();
    }
}

fn watch_loop(
    probe: &Probe,
    data: &Path,
    inbox: &Inbox,
    signal: &Signal,
    poll_interval: Duration,
    read_timeout: Duration,
) {
    let mut last_emitted: Option<Vec<LobbyOffer>> = None;
    loop {
        if signal.stopped.load(Ordering::Acquire) {
            break;
        }
        let wake_before = *signal
            .wake_count
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let offers = sweep(probe, data, signal, read_timeout);
        if signal.stopped.load(Ordering::Acquire) {
            break;
        }
        if last_emitted.as_ref() != Some(&offers) {
            inbox.send(Input::Lobbies(offers.clone()));
            last_emitted = Some(offers);
        }
        let mut guard = signal
            .wake_count
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let deadline = Instant::now() + poll_interval;
        while !signal.stopped.load(Ordering::Acquire) && *guard == wake_before {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            let (next_guard, wait) = signal
                .wake
                .wait_timeout(guard, remaining)
                .unwrap_or_else(PoisonError::into_inner);
            guard = next_guard;
            if wait.timed_out() {
                break;
            }
        }
    }
}

/// Probes every peer in `peers.json` concurrently with at most [`MAX_CONCURRENCY`] workers and
/// returns open lobbies in `peers.json` order.
fn sweep(probe: &Probe, data: &Path, signal: &Signal, read_timeout: Duration) -> Vec<LobbyOffer> {
    let peers = Peers::load(data).peers;
    if peers.is_empty() {
        return Vec::new();
    }
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<(usize, LobbyOffer)>> = Mutex::new(Vec::new());
    let workers = peers.len().min(MAX_CONCURRENCY);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    if signal.stopped.load(Ordering::Acquire) {
                        break;
                    }
                    let idx = next.fetch_add(1, Ordering::AcqRel);
                    let Some(peer) = peers.get(idx) else {
                        break;
                    };
                    if let Some(offer) = probe_one(probe, peer, data, read_timeout) {
                        results
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .push((idx, offer));
                    }
                }
            });
        }
    });
    let mut found = results.into_inner().unwrap_or_else(PoisonError::into_inner);
    found.sort_by_key(|(idx, _)| *idx);
    found.into_iter().map(|(_, offer)| offer).collect()
}

/// Probes a single peer and returns its [`LobbyOffer`] if it answers with an open room.
fn probe_one(
    probe: &Probe,
    peer: &Peer,
    data: &Path,
    read_timeout: Duration,
) -> Option<LobbyOffer> {
    let (link, relay) = probe(peer.key, peer.relay).ok()?;
    if peer.relay != Some(relay) {
        let _ = Peers::set_relay(data, &peer.key, relay);
    }
    let connection = Connection::<Message>::new(link, PINGS, PING_INTERVAL).ok()?;
    let outbox = connection.outbox();
    if outbox
        .send(&Message::Probe {
            wire: vellum_protocol::WIRE_HASH.to_owned(),
        })
        .is_err()
    {
        outbox.close();
        return None;
    }
    let reply = connection.receive_timeout(read_timeout).ok().flatten();
    outbox.close();
    match reply {
        Some(Message::Lobby(Some(summary))) => Some(LobbyOffer {
            invite: Invite {
                relay,
                key: peer.key,
            }
            .link(),
            host: summary.host,
            format: summary.format,
            open_seats: summary.open_seats,
            seats: summary.seats,
        }),
        _ => None,
    }
}
