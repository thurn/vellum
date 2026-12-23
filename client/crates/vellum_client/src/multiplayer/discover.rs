//! Background lobby discovery over past multiplayer peers (`peers.json`).
//!
//! While the player watches for open lobbies (`SessionCommand::WatchLobbies(true)`), a
//! background thread probes the peers in `<data>/multiplayer/peers.json` with bounded
//! concurrency, emits [`Input::Lobbies`] after the initial sweep and whenever the list of open
//! lobbies changes, and updates any newly discovered relay index in `peers.json`.
//!
//! The search never runs while this app hosts a room, is joining or has joined a game, and doing
//! either cancels the probes in flight. A peer that answers is probed every [`Intervals::poll`].
//! After each probe it does not answer, the wait for that peer doubles, up to
//! [`Intervals::longest`]. The relay saved for a peer is tried on every probe, and the other
//! relays at most once every [`Intervals::other_relays`]. Another `WatchLobbies(true)` is the
//! page opening again, which forgets all of that and probes every peer now.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use app_client::Input;
use vellum_host::{Handle, Inbox, spawn_named};
use vellum_link::{Connection, Invite, Link, LinkError, Outbox, PING_INTERVAL};
use vellum_link_iroh::{Cancel, Search};
use vellum_protocol::multiplayer::{LobbyOffer, Message};

use super::attempt::{self, Sweep};
use super::guest::PINGS;
use super::peers::{Peer, Peers};

/// How often the watcher re-probes a peer that answers.
pub const POLL_INTERVAL: Duration = Duration::from_secs(8);

/// The longest wait between probes of a peer that does not answer.
pub const LONGEST_INTERVAL: Duration = Duration::from_secs(60);

/// The least time between two probes of a peer that try relays other than its saved one.
pub const OTHER_RELAYS_INTERVAL: Duration = Duration::from_secs(60);

/// How the watcher paces its probes.
#[derive(Clone, Copy, Debug)]
pub struct Intervals {
    pub poll: Duration,
    pub longest: Duration,
    pub other_relays: Duration,
}

impl Default for Intervals {
    fn default() -> Self {
        Self {
            poll: POLL_INTERVAL,
            longest: LONGEST_INTERVAL,
            other_relays: OTHER_RELAYS_INTERVAL,
        }
    }
}

/// How long a single probe waits for the host's `Message::Lobby` reply (`Limits::PROBE.read`).
pub const PROBE_READ_TIMEOUT: Duration = Duration::from_secs(3);

/// The most peers probed at the same time in one sweep.
pub const MAX_CONCURRENCY: usize = 8;

/// The outcome of dialing a peer to probe for an open lobby: the opened link and the relay
/// index that reached it.
pub type ProbeResult = Result<(Box<dyn Link>, u8), LinkError>;

/// Dials the peer with a public key on the relays that the [`Search`] names, and returns the
/// opened link together with the relay index that reached it.
pub type Probe = Arc<dyn Fn([u8; 32], &Search) -> ProbeResult + Send + Sync>;

/// Whether this app hosts a room, is joining or has joined a game.
pub(crate) type Busy = Arc<dyn Fn() -> bool + Send + Sync>;

/// Manages the background lobby watcher for a `Live` session.
pub(crate) struct Discovery {
    probe: Option<Probe>,
    active: Option<Watcher>,
    /// Stopped watchers whose background thread may still be finishing an in-flight probe,
    /// joined on [`Self::end`] so no threads leak when the session shuts down.
    stopping: Vec<Handle<()>>,
    /// The open lobbies last shown, which a join of one of them is recorded as.
    offers: Arc<Mutex<Vec<LobbyOffer>>>,
    intervals: Intervals,
    read_timeout: Duration,
}

impl Default for Discovery {
    fn default() -> Self {
        Self {
            probe: None,
            active: None,
            stopping: Vec::new(),
            offers: Arc::default(),
            intervals: Intervals::default(),
            read_timeout: PROBE_READ_TIMEOUT,
        }
    }
}

struct Watcher {
    signal: Arc<Signal>,
    thread: Option<Handle<()>>,
}

#[derive(Default)]
struct Signal {
    stopped: AtomicBool,
    state: Mutex<Wake>,
    wake: Condvar,
}

#[derive(Default)]
struct Wake {
    /// How many times the page has opened again since the watcher started.
    reopened: u64,
    /// Cancels the dials of the sweep in progress.
    cancel: Cancel,
    /// The links of that sweep that wait for a reply.
    waiting: Vec<Outbox<Message>>,
}

impl Signal {
    fn lock(&self) -> MutexGuard<'_, Wake> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Cancels the probes in flight.
    fn interrupt(&self) {
        let mut state = self.lock();
        state.cancel.cancel();
        for outbox in state.waiting.drain(..) {
            outbox.close();
        }
    }

    fn stop(&self) {
        self.stopped.store(true, Ordering::Release);
        self.interrupt();
        self.wake.notify_all();
    }

    fn reopen(&self) {
        let mut state = self.lock();
        state.reopened = state.reopened.wrapping_add(1);
        self.wake.notify_all();
    }
}

impl Discovery {
    /// Installs the probe connector used to dial past peers.
    pub(crate) fn set_probe(
        &mut self,
        probe: impl Fn([u8; 32], &Search) -> ProbeResult + Send + Sync + 'static,
    ) {
        self.probe = Some(Arc::new(probe));
    }

    /// Paces the probes as `intervals` says, from the next start.
    pub(crate) fn set_intervals(&mut self, intervals: Intervals) {
        self.intervals = intervals;
    }

    /// Cancels the probes in flight, because the app now hosts or joins. The watcher stays, and
    /// searches again once `busy` allows it.
    pub(crate) fn interrupt(&self) {
        if let Some(watcher) = &self.active {
            watcher.signal.interrupt();
        }
    }

    /// Whether `invite` names the host of a lobby in the list last shown.
    pub(crate) fn offered(&self, invite: &str) -> bool {
        let key = |text: &str| Invite::parse(text).ok().map(|invite| invite.key);
        let Some(joined) = key(invite) else {
            return false;
        };
        let offers = self.offers.lock().unwrap_or_else(PoisonError::into_inner);
        offers
            .iter()
            .any(|offer| key(&offer.invite) == Some(joined))
    }

    /// Starts watching for open lobbies, or tells the active watcher that the page opened again.
    /// The watcher probes only while `busy` says no.
    pub(crate) fn start(&mut self, data: Option<&Path>, inbox: &Inbox, busy: Busy) {
        self.reap_stopping();
        if let Some(watcher) = &self.active {
            watcher.signal.reopen();
            return;
        }
        let Some(probe) = self.probe.clone() else {
            return;
        };
        let Some(data) = data.map(Path::to_owned) else {
            inbox.send(Input::Lobbies(Vec::new()));
            return;
        };
        let signal = Arc::new(Signal::default());
        let run_signal = Arc::clone(&signal);
        let inbox = inbox.clone();
        let watched = Watched {
            probe,
            data,
            signal: run_signal,
            busy,
            shown: Arc::clone(&self.offers),
            read_timeout: self.read_timeout,
        };
        let intervals = self.intervals;
        let thread = spawn_named("lobby-discovery", move || {
            watched.run(&inbox, intervals);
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

/// What the watcher remembers of one peer between sweeps.
struct Known {
    /// When to probe the peer next.
    due: Instant,
    /// How long to wait after the next probe it does not answer.
    wait: Duration,
    /// When a probe last tried relays other than the saved one.
    others_tried: Option<Instant>,
    /// The open room the peer last answered with.
    offer: Option<LobbyOffer>,
    /// Whether the peer answered its last probe, or why it did not. `None` until one ends.
    last: Option<Result<(), String>>,
}

impl Known {
    fn new(now: Instant, intervals: Intervals) -> Self {
        Self {
            due: now,
            wait: intervals.poll,
            others_tried: None,
            offer: None,
            last: None,
        }
    }

    /// Records the outcome of a probe that ended at `now`.
    fn heard(&mut self, outcome: Outcome, now: Instant, intervals: Intervals) {
        match outcome {
            Outcome::Answered(offer) => {
                self.last = Some(Ok(()));
                self.offer = offer;
                self.wait = intervals.poll;
                self.due = now + intervals.poll;
            }
            Outcome::Silent(why) => {
                self.last = Some(Err(why));
                self.offer = None;
                self.due = now + self.wait;
                self.wait = (self.wait * 2).min(intervals.longest);
            }
        }
    }
}

/// How a probe ended.
enum Outcome {
    /// The peer's app answered, with its open room if it has one. Refusing the link is an answer.
    Answered(Option<LobbyOffer>),
    /// Why nothing answered, as a record holds it.
    Silent(String),
}

/// What the watcher thread works with.
struct Watched {
    probe: Probe,
    data: PathBuf,
    signal: Arc<Signal>,
    busy: Busy,
    /// [`Discovery::offers`].
    shown: Arc<Mutex<Vec<LobbyOffer>>>,
    read_timeout: Duration,
}

impl Watched {
    fn run(&self, inbox: &Inbox, intervals: Intervals) {
        let mut known: HashMap<[u8; 32], Known> = HashMap::new();
        let mut reopened = 0;
        let mut last_emitted: Option<Vec<LobbyOffer>> = None;
        let mut last_recorded: Option<Sweep> = None;
        while !self.signal.stopped.load(Ordering::Acquire) {
            let cancel = {
                let mut state = self.signal.lock();
                if state.reopened != reopened {
                    reopened = state.reopened;
                    known.clear();
                }
                state.cancel = Cancel::default();
                state.waiting.clear();
                state.cancel.clone()
            };
            // Read after the sweep's `Cancel` is in place: whoever makes the app busy from here
            // on cancels it.
            let mut wake = Instant::now() + intervals.poll;
            if (self.busy)() {
                last_emitted = None;
            } else {
                let peers = Peers::load(&self.data).peers;
                let now = Instant::now();
                let mut due = Vec::new();
                for peer in &peers {
                    let entry = known
                        .entry(peer.key)
                        .or_insert_with(|| Known::new(now, intervals));
                    if entry.due > now {
                        continue;
                    }
                    let others = entry
                        .others_tried
                        .is_none_or(|at| now >= at + intervals.other_relays);
                    if let Some(at) = entry.others_tried
                        && !others
                        && peer.relay.is_none()
                    {
                        // There is no relay to try until the others may be tried again.
                        entry.due = at + intervals.other_relays;
                        continue;
                    }
                    if others {
                        entry.others_tried = Some(now);
                    }
                    let search = Search {
                        preferred_relay: peer.relay,
                        other_relays: others,
                        cancel: cancel.clone(),
                    };
                    due.push((peer, search));
                }
                let outcomes = self.sweep(&due);
                if cancel.is_cancelled() {
                    // A cancelled probe says nothing about its peer, which stays due.
                    last_emitted = None;
                } else {
                    let ended = Instant::now();
                    for ((peer, _), outcome) in due.iter().zip(outcomes) {
                        if let (Some(entry), Some(outcome)) = (known.get_mut(&peer.key), outcome) {
                            entry.heard(outcome, ended, intervals);
                        }
                    }
                    let offers: Vec<LobbyOffer> = peers
                        .iter()
                        .filter_map(|peer| known.get(&peer.key)?.offer.clone())
                        .collect();
                    // What every peer last said, so that a sweep of the few that are due
                    // does not read as a change.
                    let heard = peers.iter().filter_map(|peer| known.get(&peer.key));
                    let errors: BTreeSet<&String> = heard
                        .clone()
                        .filter_map(|entry| entry.last.as_ref()?.as_ref().err())
                        .collect();
                    let found = Sweep {
                        peers: peers.len(),
                        reached: heard
                            .filter(|entry| matches!(entry.last, Some(Ok(()))))
                            .count(),
                        open: offers.len(),
                        errors: errors.into_iter().cloned().collect(),
                    };
                    if last_recorded.as_ref() != Some(&found) {
                        found.record();
                        last_recorded = Some(found);
                    }
                    if last_emitted.as_ref() != Some(&offers) {
                        self.shown
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .clone_from(&offers);
                        inbox.send(Input::Lobbies(offers.clone()));
                        last_emitted = Some(offers);
                    }
                    let next = peers
                        .iter()
                        .filter_map(|peer| known.get(&peer.key).map(|entry| entry.due))
                        .min();
                    wake = next.map_or(wake, |next| next.min(ended + intervals.poll));
                }
            }
            self.sleep(wake, reopened);
        }
    }

    /// Waits until `wake`, or until the watcher stops or the page opens again.
    fn sleep(&self, wake: Instant, reopened: u64) {
        let mut state = self.signal.lock();
        while !self.signal.stopped.load(Ordering::Acquire) && state.reopened == reopened {
            let remaining = wake.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            state = self
                .signal
                .wake
                .wait_timeout(state, remaining)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }

    /// Probes the peers of `due` with at most [`MAX_CONCURRENCY`] workers, and returns each
    /// outcome, `None` for a probe that did not start.
    fn sweep(&self, due: &[(&Peer, Search)]) -> Vec<Option<Outcome>> {
        let next = AtomicUsize::new(0);
        let results: Vec<Mutex<Option<Outcome>>> = due.iter().map(|_| Mutex::new(None)).collect();
        std::thread::scope(|scope| {
            for _ in 0..due.len().min(MAX_CONCURRENCY) {
                scope.spawn(|| {
                    loop {
                        let index = next.fetch_add(1, Ordering::AcqRel);
                        let Some(((peer, search), result)) = due.get(index).zip(results.get(index))
                        else {
                            break;
                        };
                        if search.cancel.is_cancelled() || (self.busy)() {
                            break;
                        }
                        let outcome = self.probe_one(peer, search);
                        *result.lock().unwrap_or_else(PoisonError::into_inner) = Some(outcome);
                    }
                });
            }
        });
        results
            .into_iter()
            .map(|result| result.into_inner().unwrap_or_else(PoisonError::into_inner))
            .collect()
    }

    /// Probes a single peer.
    fn probe_one(&self, peer: &Peer, search: &Search) -> Outcome {
        let (link, relay) = match (self.probe)(peer.key, search) {
            Ok(reached) => reached,
            Err(LinkError::Refused(_)) => return Outcome::Answered(None),
            Err(error) => return Outcome::Silent(attempt::text(&error)),
        };
        if peer.relay != Some(relay) {
            let _ = Peers::set_relay(&self.data, &peer.key, relay);
        }
        let connection = match Connection::<Message>::new(link, PINGS, PING_INTERVAL) {
            Ok(connection) => connection,
            Err(error) => return Outcome::Silent(attempt::text(&error)),
        };
        let outbox = connection.outbox();
        {
            let mut state = self.signal.lock();
            if search.cancel.is_cancelled() {
                outbox.close();
                return Outcome::Silent(attempt::text(&LinkError::Closed));
            }
            state.waiting.push(outbox.clone());
        }
        let probe = Message::Probe {
            wire: vellum_protocol::WIRE_HASH.to_owned(),
        };
        if outbox.send(&probe).is_err() {
            outbox.close();
            return Outcome::Silent(attempt::text(&LinkError::Closed));
        }
        let reply = connection.receive_timeout(self.read_timeout).ok().flatten();
        outbox.close();
        match reply {
            Some(Message::Lobby(summary)) => Outcome::Answered(summary.map(|summary| {
                LobbyOffer {
                    invite: Invite {
                        relay,
                        key: peer.key,
                    }
                    .link(),
                    host: summary.host,
                    format: summary.format,
                    open_seats: summary.open_seats,
                    seats: summary.seats,
                }
            })),
            _ => Outcome::Silent("The peer did not answer the search.".into()),
        }
    }
}
