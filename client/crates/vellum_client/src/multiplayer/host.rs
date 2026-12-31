//! The host's service: the room of a game of several human players, and the links to the
//! guests' apps.
//!
//! The host's app runs the only engine. [`Hosting`] keeps the room, one thread that opens the
//! endpoint and then accepts guests' links from it, and one thread per guest link, which reads
//! that guest's messages. The room is shown before its endpoint is open, because opening it waits
//! for a relay: the invite is empty until the endpoint opens, and the room is shown again with it.
//! The host's invite is empty again while the open endpoint has lost its relay. A guest's commands act only for the seat its key holds, through the `_as` forms
//! of `Sessions`' commands, and each guest is sent only the views of its own seat
//! (`Sessions::set_seat_views`).
//!
//! The host trusts nothing a guest sends. A frame over the wire's limits, one that does not
//! decode, or a message only a host sends closes that guest's link with a journal line, and
//! the guest's seat shows it disconnected. During the game the seat waits for its guest to
//! connect again with the same key; any other key is refused.
//!
//! No call into `Sessions` is made while the room's lock is held: the game's thread takes
//! that lock to send a guest its view, and a command waits on the game's thread.

mod answer;
mod endpoint;
mod handle;
mod own;
mod probe;
mod room;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::Instant;

use app_client::Input;
use vellum_host::{Handle, Inbox, spawn_named};
use vellum_link::{Connection, Link, LinkError, Outbox};
use vellum_protocol::match_play::{MatchId, MatchPhase};
use vellum_protocol::multiplayer::{Message, Refusal, RoomState};
use vellum_protocol::protocol::Status;
use vellum_protocol::{GameUpdate, MatchLength, SessionError, SessionId, SupplementLists};
use vellum_session::{Seat, Sessions, StartGame};

use super::attempt::{self, GuestLink, Stage};
use super::links::peer_link;
pub use endpoint::{Accept, Endpoint, LOST, Online, Open, RETRY, Timing};
use handle::handle;
use probe::probe_summary;
pub(crate) use room::Room;
pub use room::{CONSTRUCTED, DANDAN};
use room::{Key, Place, Player, Reopened};

use super::guest::PINGS;

/// The most links that may wait to say `Hello` at once. A room has at most five guests, so
/// eight leaves room for guests reconnecting while others join. A link over the cap is closed
/// at once, before any thread is started for it, so that a peer opening links in a loop can't
/// grow the host's threads and memory without bound.
pub const PENDING_LINKS: usize = 8;

/// A room this app hosts, and the threads that serve its guests.
pub struct Hosting {
    shared: Arc<Shared>,
    accepting: Option<Handle<()>>,
}

/// What the session thread, the accepting thread, the guests' threads and the game's thread
/// share.
pub(crate) struct Shared {
    state: Mutex<State>,
    sessions: Arc<Sessions>,
    inbox: Inbox,
    data: Option<PathBuf>,
    /// The invite, once the endpoint has opened.
    invite: OnceLock<String>,
    /// Whether the open endpoint has been without its relay for [`Timing::lost`]. The host's
    /// room is shown without its invite meanwhile.
    unreachable: AtomicBool,
    /// Closes the endpoint once it has opened, until the room ends and takes it. The accepting
    /// thread puts it here only while `closing` is unset, under this lock, and closes the
    /// endpoint itself otherwise.
    close: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    /// The host's release commit, which a guest's must match when both name one.
    version: Option<String>,
    timing: Timing,
    closing: AtomicBool,
    /// How many links have been accepted and have not yet said `Hello` (or failed to).
    pending: AtomicUsize,
    threads: Mutex<Vec<Handle<()>>>,
}

/// One link counted in `Shared::pending`, which it leaves when dropped.
struct Pending(Arc<Shared>);

impl Pending {
    /// Counts one more pending link, or `None` when [`PENDING_LINKS`] are pending already.
    fn enter(shared: &Arc<Shared>) -> Option<Self> {
        shared
            .pending
            .try_update(Ordering::AcqRel, Ordering::Acquire, |pending| {
                (pending < PENDING_LINKS).then_some(pending + 1)
            })
            .ok()
            .map(|_| Self(Arc::clone(shared)))
    }
}

impl Drop for Pending {
    fn drop(&mut self) {
        self.0.pending.fetch_sub(1, Ordering::AcqRel);
    }
}

struct State {
    room: Room,
    match_id: Option<MatchId>,
    /// The link of each seat's guest while it is connected, by seat.
    links: Vec<Option<Linked>>,
    /// The latest view of each seat's guest, sent again when the guest reconnects.
    latest: Vec<Option<Box<GameUpdate>>>,
    /// Every link open, by its number, so that `end` closes even those that never said
    /// `Hello`.
    opened: Vec<(u64, Outbox<Message>)>,
    /// The keys of the guests the host removed, whom the room refuses from then on.
    removed: Vec<Key>,
    generation: u64,
}

/// A guest's link, numbered so that a link replaced by a reconnection does not mark the seat
/// disconnected when its thread ends.
struct Linked {
    generation: u64,
    outbox: Outbox<Message>,
}

/// What a guest's thread does after a message.
pub(super) enum Flow {
    Go,
    Leave,
    Bad(&'static str),
}

impl Hosting {
    /// Hosts `room` on the endpoint `open` opens, playing its game in `sessions` and showing
    /// the host the room through `inbox`. It returns, and shows the room, at once: the room's
    /// thread opens the endpoint, shows the room again with its invite, and then accepts guests.
    pub(crate) fn open(
        room: Room,
        open: Box<dyn Fn() -> Result<Endpoint, LinkError> + Send>,
        sessions: Arc<Sessions>,
        inbox: Inbox,
        data: Option<PathBuf>,
        timing: Timing,
        version: Option<String>,
    ) -> Self {
        let timed = room.timed();
        let seats = room.seats.len();
        let shared = Arc::new(Shared {
            state: Mutex::new(State {
                room,
                match_id: None,
                links: std::iter::repeat_with(|| None).take(seats).collect(),
                latest: vec![None; seats],
                opened: Vec::new(),
                removed: Vec::new(),
                generation: 0,
            }),
            sessions,
            inbox,
            data,
            invite: OnceLock::new(),
            unreachable: AtomicBool::new(false),
            close: Mutex::new(None),
            version,
            timing,
            closing: AtomicBool::new(false),
            pending: AtomicUsize::new(0),
            threads: Mutex::new(Vec::new()),
        });
        shared.lock().broadcast(&shared, None);
        // Keep time even while the endpoint is offline or still opening.
        if timed {
            let host = Arc::clone(&shared);
            let countdown = spawn_named("multiplayer-sideboard", move || {
                while !host.closing.load(Ordering::Acquire) {
                    if let Err(error) = host.sessions.tick_sideboard() {
                        warn(
                            "could not advance the sideboard clock",
                            &format!("{error:?}"),
                        );
                    }
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
            });
            lock(&shared.threads).push(countdown);
        }
        let accepting = Arc::clone(&shared);
        let thread = spawn_named("multiplayer-accept", move || {
            let Some(accept) = endpoint::open(&accepting, &*open) else {
                return;
            };
            accept_guests(&accepting, accept);
        });
        Self {
            shared,
            accepting: Some(thread),
        }
    }

    /// The handle the game's views reach this room through.
    pub(crate) fn shared(&self) -> Arc<Shared> {
        Arc::clone(&self.shared)
    }

    /// Before the start, switches the open seat `seat` to the AI (`agent`) or back.
    pub(crate) fn set_agent(&self, seat: u8, agent: bool) -> Result<(), SessionError> {
        self.change(|room| room.set_agent(seat, agent))
    }

    /// Before the start, adds an open seat, or one the AI plays (`Room::add_seat`).
    pub(crate) fn add_seat(&self, agent: bool) -> Result<(), SessionError> {
        let mut state = self.shared.lock();
        if !state.room.add_seat(agent) {
            return Err(SessionError::NotHost);
        }
        let seats = state.room.seats.len();
        state.links.resize_with(seats, || None);
        state.latest.resize(seats, None);
        state.broadcast(&self.shared, None);
        Ok(())
    }

    /// Before the start, removes the seat `seat` (`Room::remove_seat`). A guest in it has its
    /// link closed, and its key is refused from then on, so that it does not take a seat
    /// again. The guests after a removed seat keep their links, one seat further up.
    pub(crate) fn remove(&self, seat: u8) -> Result<(), SessionError> {
        let mut state = self.shared.lock();
        let removal = state.room.remove_seat(seat).ok_or(SessionError::NotHost)?;
        let at = usize::from(seat);
        let link = if removal.gone {
            state.latest.remove(at);
            state.links.remove(at)
        } else {
            state.links[at].take()
        };
        if let Some(key) = removal.guest {
            state.removed.push(key);
        }
        if let Some(linked) = link {
            linked.outbox.close();
        }
        state.broadcast(&self.shared, None);
        Ok(())
    }

    /// During the game, opens the seat of the disconnected guest in `seat` for a guest on
    /// another device, which the next unknown key takes. The old guest's key is refused from
    /// then on.
    pub(crate) fn reopen(&self, seat: u8) -> Result<(), SessionError> {
        let mut state = self.shared.lock();
        let key = state.room.reopen(seat).ok_or(SessionError::NotHost)?;
        if let Reopened::Freed(key) = key {
            state.removed.push(key);
        }
        state.broadcast(&self.shared, None);
        Ok(())
    }

    /// Before the start, the host is called `name` from now on. Empty shows as "Player".
    pub(crate) fn rename(&self, name: &str) -> Result<(), SessionError> {
        self.change(|room| room.rename(0, name))
    }

    /// Before the start, the host plays `deck`.
    pub(crate) fn pick_deck(&self, deck: &str) -> Result<(), SessionError> {
        self.change(|room| room.pick_deck(0, deck))
    }

    /// Before the start, the host brings `supplement` ([`Room::pick_supplement`]).
    pub(crate) fn pick_supplement(
        &self,
        supplement: Option<&SupplementLists>,
    ) -> Result<(), SessionError> {
        self.change(|room| room.pick_supplement(0, supplement))
    }

    /// The opening deal and match length once every guest is ready. The AI fills open seats.
    pub(crate) fn start(
        &self,
        seed: u64,
    ) -> Result<(StartGame, MatchLength, String), SessionError> {
        let mut state = self.shared.lock();
        let (opening, length) = state.room.start(seed).ok_or(SessionError::NotHost)?;
        state.broadcast(&self.shared, None);
        Ok((opening, length, state.room.format.clone()))
    }

    /// Whether the room is open on the unfinished game saved as `save`.
    pub(crate) fn hosts_game(&self, save: &str) -> bool {
        let state = self.shared.lock();
        !state.room.over && state.room.save.as_deref() == Some(save)
    }

    /// The game did not start or resume: the room gathers again, and the seats `start` gave to
    /// the AI are open again.
    pub(crate) fn start_failed(&self) {
        let mut state = self.shared.lock();
        state.room.unstart();
        state.broadcast(&self.shared, None);
    }

    /// After the game, gathers the room again with the same seats and decks.
    pub(crate) fn again(&self) -> Result<(), SessionError> {
        let mut state = self.shared.lock();
        if !state.room.again() {
            return Err(SessionError::NotHost);
        }
        state.match_id = None;
        state.latest.fill(None);
        state.broadcast(&self.shared, None);
        Ok(())
    }

    /// Hands the seat of a guest that has dropped (or any guest's) to the AI until the guest
    /// connects again.
    pub(crate) fn let_agent_play(&self, seat: u8) -> Result<(), SessionError> {
        let session = {
            let state = self.shared.lock();
            match (state.room.state(), state.room.seats.get(usize::from(seat))) {
                (
                    RoomState::Playing { session },
                    Some(Place {
                        player: Player::Guest { .. },
                        ..
                    }),
                ) => session,
                _ => return Err(SessionError::NotHost),
            }
        };
        self.shared
            .sessions
            .hand_to_agent(Seat::ALL[usize::from(seat)], session)?;
        let mut state = self.shared.lock();
        state.room.seats[usize::from(seat)].handed = true;
        // A guest that connected again meanwhile takes its seat back at once.
        if state.room.seats[usize::from(seat)].connected {
            state.room.seats[usize::from(seat)].handed = false;
            drop(state);
            self.shared
                .sessions
                .take_back(Seat::ALL[usize::from(seat)], session)?;
        }
        Ok(())
    }

    fn change(&self, change: impl FnOnce(&mut Room) -> bool) -> Result<(), SessionError> {
        let mut state = self.shared.lock();
        if !change(&mut state.room) {
            return Err(SessionError::NotHost);
        }
        state.broadcast(&self.shared, None);
        Ok(())
    }

    /// Closes the endpoint and every guest's link, and waits for their threads.
    pub(crate) fn end(&mut self) {
        self.stop();
        if let Some(close) = lock(&self.shared.close).take() {
            close();
        }
        for (_, outbox) in &lock(&self.shared.state).opened {
            outbox.close();
        }
        if let Some(thread) = self.accepting.take() {
            let _ = thread.join();
        }
        for thread in std::mem::take(&mut *lock(&self.shared.threads)) {
            let _ = thread.join();
        }
    }
}

impl Hosting {
    /// Marks the room closing, under its lock, so that no room view of it is sent or saved once
    /// this returns, even by a guest's thread that is changing it now.
    fn stop(&self) {
        let _state = self.shared.lock();
        if !self.shared.closing.swap(true, Ordering::AcqRel) {
            self.shared.inbox.send(Input::Links(Vec::new()));
        }
    }

    /// Ends the room as `end` does, without waiting: it stops sending room views at once, and
    /// a thread closes its endpoint and links. Closing an endpoint takes most of a second, which
    /// opening the next room must not wait for.
    pub(crate) fn end_later(self) {
        self.stop();
        let mut hosting = self;
        drop(spawn_named("multiplayer-close", move || hosting.end()));
    }
}

/// Accepts guests' links until the endpoint closes, serving each on a thread of its own.
fn accept_guests(accepting: &Arc<Shared>, mut accept: Accept) {
    loop {
        match accept() {
            Ok(link) if !accepting.closing.load(Ordering::Acquire) => {
                let Some(pending) = Pending::enter(accepting) else {
                    // Dropping the link closes it.
                    drop(link);
                    vellum_session::journal::warn(
                        "multiplayer",
                        "a guest's link is closed: too many links have not said Hello",
                        serde_json::json!({ "pending": PENDING_LINKS }),
                    );
                    continue;
                };
                let serving = Arc::clone(accepting);
                let thread = spawn_named("multiplayer-host-guest", move || {
                    serve(&serving, link, pending);
                });
                let mut threads = lock(&accepting.threads);
                threads.retain(|thread| !thread.is_finished());
                threads.push(thread);
            }
            Ok(_) | Err(LinkError::Closed) => return,
            Err(error) => warn("a guest's connection failed", &error),
        }
    }
}

impl Drop for Hosting {
    fn drop(&mut self) {
        self.end();
    }
}

impl Shared {
    pub(super) fn plays(&self, session: SessionId) -> bool {
        self.lock().room.session == Some(session)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        lock(&self.state)
    }

    /// A view of `seat`, a guest's: kept for its reconnection and sent to it.
    pub(crate) fn seat_view(&self, seat: Seat, update: GameUpdate) {
        let at = usize::from(seat.get());
        let mut state = self.lock();
        if at >= state.latest.len() || state.room.session != Some(update.session) {
            return;
        }
        state.finish_on(self, &update);
        // A resumed room assumes an absent guest may need control back.
        // During a break there is no running game to take back from the AI.
        if update
            .view
            .match_view
            .as_ref()
            .is_some_and(|view| view.phase == MatchPhase::Sideboarding)
        {
            state.room.seats[at].handed = false;
        }
        let update = Box::new(update);
        if let Some(linked) = &state.links[at] {
            let _ = linked.outbox.send(&Message::Update(update.clone()));
        }
        state.latest[at] = Some(update);
    }

    /// A view of the host's own seat: the room is over when the room's game is.
    pub(crate) fn host_view(&self, update: &GameUpdate) {
        self.lock().finish_on(self, update);
    }

    /// Bind the room before the worker sends either seat a view. A rewind keeps the
    /// replay name, while the next deal keeps the match ID and gets a new replay.
    pub(crate) fn game_started(
        &self,
        session: SessionId,
        save: Option<&str>,
        match_id: Option<MatchId>,
    ) {
        let mut state = self.lock();
        let same_save = save.is_some() && state.room.save.as_deref() == save;
        let same_match = match_id.is_some() && state.match_id == match_id;
        if state.room.over || !(state.room.starting || same_save || same_match) {
            return;
        }
        state.latest.fill(None);
        state.match_id = match_id;
        state.room.session = Some(session);
        state.room.save = save.map(str::to_owned);
        state.room.begun();
        state.broadcast(self, None);
    }
}

impl State {
    /// A terminal board stays in play while either player can sideboard.
    fn finish_on(&mut self, shared: &Shared, update: &GameUpdate) {
        let over = update.view.match_view.as_ref().map_or_else(
            || matches!(update.view.status, Status::Over { .. }),
            |view| view.phase == MatchPhase::Finished,
        );
        if over
            && self.room.state()
                == (RoomState::Playing {
                    session: update.session,
                })
        {
            self.room.finish();
            self.broadcast(shared, None);
        }
    }

    /// Sends every connected guest but `except` the room as it sees it, shows the host the
    /// room, and keeps it in `room.json`.
    fn broadcast(&self, shared: &Shared, except: Option<u8>) {
        // A room that has ended is replaced by the next one, whose view and `room.json` an
        // ended room's late change must not overwrite.
        if shared.closing.load(Ordering::Acquire) {
            return;
        }
        for (seat, linked) in self.links.iter().enumerate() {
            let seat = u8::try_from(seat).expect("a room has at most six seats");
            if let Some(linked) = linked
                && Some(seat) != except
            {
                let _ = linked.outbox.send(&Message::Room(self.view(shared, seat)));
            }
        }
        shared.inbox.send(Input::Room(self.view(shared, 0)));
        self.show_links(shared);
        if let Some(data) = &shared.data
            && let Err(error) = self.room.write(data)
        {
            warn("the room could not be saved", &error);
        }
    }

    /// Tells the host's client how each connected guest is reached.
    fn show_links(&self, shared: &Shared) {
        if shared.closing.load(Ordering::Acquire) {
            return;
        }
        let links = (self.room.seats.iter().zip(&self.links))
            .filter_map(|(place, linked)| match (&place.player, linked) {
                (Player::Guest { name, .. }, Some(linked)) => {
                    Some(peer_link(name, &linked.outbox.peer()))
                }
                _ => None,
            })
            .collect();
        shared.inbox.send(Input::Links(links));
    }

    /// The seat whose guest's link is the one numbered `generation`, while it holds one. A
    /// guest's seat moves up when the host removes a seat before it.
    fn seat_of_link(&self, generation: u64) -> Option<u8> {
        let at = (self.links.iter())
            .position(|linked| linked.as_ref().is_some_and(|l| l.generation == generation))?;
        u8::try_from(at).ok()
    }

    fn view(&self, shared: &Shared, you: u8) -> vellum_protocol::multiplayer::RoomView {
        let mut view = self.room.view(you);
        // A guest keeps the invite: it may still have a direct path to the host.
        view.invite = if you == 0 && shared.unreachable.load(Ordering::Acquire) {
            String::new()
        } else {
            shared.invite.get().cloned().unwrap_or_default()
        };
        view
    }
}

/// Serves one guest's link until it closes: its `Hello`, then its messages.
/// `pending` counts the link until its `Hello` arrives or the wait for it ends.
fn serve(shared: &Arc<Shared>, link: Box<dyn Link>, pending: Pending) {
    let key = link.peer().key;
    let mut connection = match Connection::new(link, PINGS, shared.timing.ping) {
        Ok(connection) => connection,
        Err(error) => return warn("a guest's link did not start", &error),
    };
    let outbox = connection.outbox();
    let generation = {
        let mut state = shared.lock();
        state.generation += 1;
        let generation = state.generation;
        state.opened.push((generation, outbox.clone()));
        generation
    };
    serve_link(shared, &mut connection, &outbox, key, generation, pending);
    outbox.close();
    shared.lock().opened.retain(|(open, _)| *open != generation);
}

/// Serves the link numbered `generation` of the guest with `key`.
fn serve_link(
    shared: &Arc<Shared>,
    connection: &mut Connection<Message>,
    outbox: &Outbox<Message>,
    key: Option<[u8; 32]>,
    generation: u64,
    pending: Pending,
) {
    if shared.closing.load(Ordering::Acquire) {
        return;
    }
    let started = Instant::now();
    // A link that fails before its `Hello` has no `attempt`.
    let unnamed = |outcome: &str, error: Option<&LinkError>| {
        let route = connection.peer().route;
        GuestLink::accepted(started, None, None, route).finish(outcome, route, error);
    };
    let (name, relay, modules, mut log) = match connection.receive_timeout(shared.timing.hello) {
        Ok(Some(Message::Probe { wire })) => {
            drop(pending);
            let _ = outbox.finish(&Message::Lobby(probe_summary(shared, &wire, key)));
            return;
        }
        Ok(Some(Message::Hello {
            wire,
            version,
            modules,
            name,
            attempt,
            relay,
        })) => {
            let route = connection.peer().route;
            let mut log = GuestLink::accepted(started, Some(attempt), relay, route);
            log.reached(Stage::Hello);
            if let Some(refusal) = mismatch(shared, &wire, version.as_deref()) {
                log.finish("version mismatch", route, None);
                let _ = outbox.finish(&Message::Refused(refusal));
                return;
            }
            (name, relay, modules, log)
        }
        Ok(Some(_)) => {
            unnamed("not Hello", None);
            return close(outbox, "a guest's first message was not Hello");
        }
        Ok(None) => {
            unnamed("no Hello", None);
            return close(outbox, "a guest did not say Hello in time");
        }
        Err(error) => {
            unnamed("no Hello", Some(&error));
            return warn("a guest's Hello did not arrive", &error);
        }
    };
    drop(pending);
    let Some(key) = key else {
        return close(outbox, "a guest's link has no authenticated key");
    };
    let (seat, take_back) = match admit(
        shared,
        Key(key),
        (&name, relay),
        &modules,
        outbox,
        generation,
    ) {
        Ok(admitted) => admitted,
        Err(refusal) => {
            let outcome = match refusal {
                Refusal::Mismatch { .. } => "version mismatch",
                Refusal::Full => "room full",
                Refusal::Started => "game started",
            };
            log.finish(outcome, connection.peer().route, None);
            let _ = outbox.finish(&Message::Refused(refusal));
            return;
        }
    };
    log.reached(Stage::Welcome);
    log.finish("welcomed", connection.peer().route, None);
    let id = log.attempt().map(str::to_owned);
    connection.watch_route(move |route| attempt::route_changed(id.as_deref(), route));
    let measured = Arc::clone(shared);
    connection.watch_round_trip(move |_| measured.lock().show_links(&measured));
    if let Some(session) = take_back
        && let Err(error) = (shared.sessions).take_back(Seat::ALL[usize::from(seat)], session)
    {
        warn("a guest's seat was not given back", &error);
    }
    loop {
        match connection.receive() {
            Ok(message) => match handle(shared, generation, message, outbox) {
                Flow::Go => {}
                Flow::Leave => break,
                Flow::Bad(reason) => {
                    close(outbox, reason);
                    break;
                }
            },
            Err(error) => {
                // Ending the room closes every link, which is no drop.
                if !shared.closing.load(Ordering::Acquire) {
                    attempt::link_dropped(log.attempt(), &error);
                }
                break;
            }
        }
    }
    disconnect(shared, generation);
}

/// Clear the seat's connection only if this link still owns it.
fn disconnect(shared: &Shared, generation: u64) {
    let mut state = shared.lock();
    if let Some(seat) = state.seat_of_link(generation) {
        state.links[usize::from(seat)] = None;
        if let Some(place) = state.room.seats.get_mut(usize::from(seat))
            && matches!(place.player, Player::Guest { .. })
        {
            place.connected = false;
        }
        state.broadcast(shared, None);
    }
}

/// The refusal of a guest whose app is another version: another wire, or another release
/// commit when both apps name one.
fn mismatch(shared: &Shared, wire: &str, version: Option<&str>) -> Option<Refusal> {
    let commits_differ =
        matches!((version, shared.version.as_deref()), (Some(a), Some(b)) if a != b);
    (wire != vellum_protocol::WIRE_HASH || commits_differ).then(|| Refusal::Mismatch {
        version: shared.version.clone(),
    })
}

/// Seats the guest, welcomes it with the room and its seat's latest view, and shows everyone
/// else the room. Returns the seat, and the game in which the guest takes its seat back from
/// the AI, if it does.
fn admit(
    shared: &Shared,
    key: Key,
    (name, relay): (&str, Option<u8>),
    modules: &BTreeMap<String, String>,
    outbox: &Outbox<Message>,
    generation: u64,
) -> Result<(u8, Option<SessionId>), Refusal> {
    let (seat, take_back) = {
        let mut state = shared.lock();
        if state.removed.contains(&key) {
            return Err(Refusal::Full);
        }
        let seat = state
            .room
            .admit(key, name, modules, shared.version.as_deref())?;
        let at = usize::from(seat);
        let replaced = state.links[at].replace(Linked {
            generation,
            outbox: outbox.clone(),
        });
        if let Some(old) = replaced {
            old.outbox.close();
        }
        if let Some(data) = &shared.data
            && let Player::Guest { name, .. } = &state.room.seats[at].player
            && let Err(error) = super::peers::Peers::record(data, key.0, name, relay)
        {
            warn("the peer history could not be saved", &error);
        }
        let room = state.view(shared, seat);
        let _ = outbox.send(&Message::Welcome { seat, room });
        let playing = match state.room.state() {
            RoomState::Playing { session } => Some(session),
            RoomState::Gathering | RoomState::Over => None,
        };
        // After the game, until Play again clears it, the latest view shows the game's end, which
        // a guest that reconnects then is shown again as it was before it dropped.
        let shown = playing.is_some() || state.room.state() == RoomState::Over;
        if shown && let Some(view) = &state.latest[at] {
            let _ = outbox.send(&Message::Update(view.clone()));
        }
        let handed = std::mem::take(&mut state.room.seats[at].handed);
        state.broadcast(shared, Some(seat));
        (seat, playing.filter(|_| handed))
    };
    Ok((seat, take_back))
}

fn close(outbox: &Outbox<Message>, reason: &str) {
    vellum_session::journal::warn("multiplayer", reason, serde_json::json!({}));
    outbox.close();
}

pub(super) fn warn(what: &str, error: &dyn std::fmt::Display) {
    vellum_session::journal::warn(
        "multiplayer",
        what,
        serde_json::json!({ "error": attempt::text(error) }),
    );
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
