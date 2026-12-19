//! The host's service: the room of a game of several human players, and the links to the
//! guests' apps.
//!
//! The host's app runs the only engine. [`Hosting`] keeps the room, one thread that opens the
//! endpoint and then accepts guests' links from it, and one thread per guest link, which reads
//! that guest's messages. The room is shown before its endpoint is open, because opening it waits
//! for a relay: the invite is empty until the endpoint opens, and the room is shown again with it. A guest's commands act only for the seat its key holds, through the `_as` forms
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
mod room;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use app_client::{Failure, Input};
use vellum_host::{Handle, Inbox, spawn_named};
use vellum_link::{Connection, HANDSHAKE_TIMEOUT, Invite, Link, LinkError, Outbox, PING_INTERVAL};
use vellum_protocol::multiplayer::{Message, Refusal, RoomState};
use vellum_protocol::protocol::Status;
use vellum_protocol::{GameUpdate, SessionError, SessionId};
use vellum_session::{Seat, Sessions, StartGame};

use answer::answer;
pub(crate) use room::Room;
pub use room::{CONSTRUCTED, DANDAN};
use room::{Key, Place, Player, Reopened};

use super::guest::PINGS;

/// The most links that may wait to say `Hello` at once. A room has at most five guests, so
/// eight leaves room for guests reconnecting while others join. A link over the cap is closed
/// at once, before any thread is started for it, so that a peer opening links in a loop can't
/// grow the host's threads and memory without bound.
pub const PENDING_LINKS: usize = 8;

/// Waits for the next guest's link. It fails with `LinkError::Closed` once the endpoint has
/// closed, which ends the accepting thread.
pub type Accept = Box<dyn FnMut() -> Result<Box<dyn Link>, LinkError> + Send>;

/// An open endpoint that guests reach with its invite.
pub struct Endpoint {
    pub invite: Invite,
    pub accept: Accept,
    /// Closes the endpoint, so that a waiting `accept` fails with `LinkError::Closed`.
    pub close: Box<dyn FnOnce() + Send>,
}

/// Opens the host's endpoint with the key kept in the file at this path, making the key
/// first if the file does not exist. The room's own thread calls it, so it may wait on the
/// network, and calls it again after [`Timing::retry`] while it fails.
pub type Open = Arc<dyn Fn(&Path) -> Result<Endpoint, LinkError> + Send + Sync>;

/// How long a room whose endpoint failed to open waits before it tries again.
pub const RETRY: Duration = Duration::from_secs(5);

/// How a host waits on its guests. Tests shorten these.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    /// How often each side pings the other ([`PING_INTERVAL`]).
    pub ping: Duration,
    /// How long a new link may take to say `Hello`.
    pub hello: Duration,
    /// How long a room whose endpoint failed to open waits before it tries again ([`RETRY`]).
    pub retry: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            ping: PING_INTERVAL,
            hello: HANDSHAKE_TIMEOUT,
            retry: RETRY,
        }
    }
}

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
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |pending| {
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
enum Flow {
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
        let seats = room.seats.len();
        let shared = Arc::new(Shared {
            state: Mutex::new(State {
                room,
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
            close: Mutex::new(None),
            version,
            timing,
            closing: AtomicBool::new(false),
            pending: AtomicUsize::new(0),
            threads: Mutex::new(Vec::new()),
        });
        shared.lock().broadcast(&shared, None);
        let accepting = Arc::clone(&shared);
        let thread = spawn_named("multiplayer-accept", move || {
            let Some(accept) = open_endpoint(&accepting, &*open) else {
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

    /// Whether `invite` reaches this room: its endpoint key is the room's. The relay part
    /// can differ between links to one room, so only the key is compared.
    pub(crate) fn owns(&self, invite: &Invite) -> bool {
        // Until the endpoint opens the invite is unset, and no invite reaches the room yet.
        self.shared
            .invite
            .get()
            .is_some_and(|own| Invite::parse(own).is_ok_and(|own| own.key == invite.key))
    }

    /// Shows the host the room again, as when it opens.
    pub(crate) fn show(&self) {
        let state = self.shared.lock();
        self.shared
            .inbox
            .send(Input::Room(state.view(&self.shared, 0)));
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

    /// The game to start, dealt from `seed`, once every guest is ready. Open seats become the
    /// AI's.
    pub(crate) fn start(&self, seed: u64) -> Result<StartGame, SessionError> {
        let mut state = self.shared.lock();
        let start = state.room.start(seed).ok_or(SessionError::NotHost)?;
        state.broadcast(&self.shared, None);
        Ok(start)
    }

    /// The room's game started (or resumed) as `session`, saving to the replay `save`.
    pub(crate) fn started(&self, session: SessionId, save: Option<String>) {
        self.shared.lock().started(&self.shared, session, save);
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
        let result = self.change(Room::again);
        lock(&self.shared.state).latest.fill(None);
        result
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
        self.shared.closing.store(true, Ordering::Release);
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

/// Opens the room's endpoint on its accepting thread, trying again every `Timing::retry` while it
/// fails, and shows the room with its invite. The first failure raises a notice. `None` once
/// the room has ended, in which case an endpoint opened late is closed here.
fn open_endpoint(
    shared: &Arc<Shared>,
    open: &dyn Fn() -> Result<Endpoint, LinkError>,
) -> Option<Accept> {
    let mut told = false;
    loop {
        if shared.closing.load(Ordering::Acquire) {
            return None;
        }
        let error = match open() {
            Ok(endpoint) => {
                let mut close = lock(&shared.close);
                if shared.closing.load(Ordering::Acquire) {
                    drop(close);
                    (endpoint.close)();
                    return None;
                }
                *close = Some(endpoint.close);
                drop(close);
                let _ = shared.invite.set(endpoint.invite.link());
                shared.lock().broadcast(shared, None);
                return Some(endpoint.accept);
            }
            Err(error) => error,
        };
        warn("the host's endpoint did not open", &error);
        if !told {
            told = true;
            shared.inbox.send(Input::Failure(Failure::HostUnreachable));
        }
        let until = Instant::now() + shared.timing.retry;
        while Instant::now() < until {
            if shared.closing.load(Ordering::Acquire) {
                return None;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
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
    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        lock(&self.state)
    }

    /// A view of `seat`, a guest's: kept for its reconnection and sent to it.
    pub(crate) fn seat_view(&self, seat: Seat, update: GameUpdate) {
        let at = usize::from(seat.get());
        let mut state = self.lock();
        if at >= state.latest.len() {
            return;
        }
        state.finish_on(self, &update);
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

    /// A game started as `session`, saving to the replay whose stem is `save`. When that is
    /// the room's unfinished game, the game took the place of the room's earlier session: the
    /// console rewound it, or the host resumed it after its engine panicked. The room plays it
    /// from now on, and its guests, who stayed connected, are sent its views as it plays.
    pub(crate) fn game_started(&self, session: SessionId, save: Option<&str>) {
        let mut state = self.lock();
        if save.is_some() && !state.room.over && state.room.save.as_deref() == save {
            state.started(self, session, None);
        }
    }
}

impl State {
    /// The room's game started (or resumed) as `session`, saving to the replay `save`.
    fn started(&mut self, shared: &Shared, session: SessionId, save: Option<String>) {
        self.room.session = Some(session);
        self.room.begun();
        self.room.over = false;
        if save.is_some() {
            self.room.save = save;
        }
        self.broadcast(shared, None);
    }

    /// Ends the room when `update` shows its game over.
    fn finish_on(&mut self, shared: &Shared, update: &GameUpdate) {
        let over = matches!(update.view.status, Status::Over { .. });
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
        if let Some(data) = &shared.data
            && let Err(error) = self.room.write(data)
        {
            warn("the room could not be saved", &error);
        }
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
        view.invite = shared.invite.get().cloned().unwrap_or_default();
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
    let name = match connection.receive_timeout(shared.timing.hello) {
        Ok(Some(Message::Hello {
            wire,
            version,
            name,
        })) => {
            if let Some(refusal) = mismatch(shared, &wire, version.as_deref()) {
                let _ = outbox.finish(&Message::Refused(refusal));
                return;
            }
            name
        }
        Ok(Some(_)) => return close(outbox, "a guest's first message was not Hello"),
        Ok(None) => return close(outbox, "a guest did not say Hello in time"),
        Err(error) => return warn("a guest's Hello did not arrive", &error),
    };
    drop(pending);
    let Some(key) = key else {
        return close(outbox, "a guest's link has no authenticated key");
    };
    let (seat, take_back) = match admit(shared, Key(key), &name, outbox, generation) {
        Ok(admitted) => admitted,
        Err(refusal) => {
            let _ = outbox.finish(&Message::Refused(refusal));
            return;
        }
    };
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
            Err(LinkError::Closed) => break,
            Err(error) => {
                warn("a guest's link is closed for a bad frame", &error);
                break;
            }
        }
    }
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
    name: &str,
    outbox: &Outbox<Message>,
    generation: u64,
) -> Result<(u8, Option<SessionId>), Refusal> {
    let mut state = shared.lock();
    if state.removed.contains(&key) {
        return Err(Refusal::Full);
    }
    let seat = state.room.admit(key, name)?;
    let at = usize::from(seat);
    let replaced = state.links[at].replace(Linked {
        generation,
        outbox: outbox.clone(),
    });
    if let Some(old) = replaced {
        old.outbox.close();
    }
    let room = state.view(shared, seat);
    let _ = outbox.send(&Message::Welcome { seat, room });
    let playing = match state.room.state() {
        RoomState::Playing { session } => Some(session),
        RoomState::Gathering | RoomState::Over => None,
    };
    if playing.is_some()
        && let Some(view) = &state.latest[at]
    {
        let _ = outbox.send(&Message::Update(view.clone()));
    }
    let handed = std::mem::take(&mut state.room.seats[at].handed);
    state.broadcast(shared, Some(seat));
    Ok((seat, playing.filter(|_| handed)))
}

/// Acts on one message of the guest whose link is numbered `generation`. A message from a
/// link that no longer holds a seat ends it.
fn handle(shared: &Shared, generation: u64, message: Message, outbox: &Outbox<Message>) -> Flow {
    // A change the guest asks for in its own seat, which every guest sees when it is made and
    // which the asking guest is told was not made by the room as it was.
    let change = |change: &dyn Fn(&mut Room, u8) -> bool| {
        let mut state = shared.lock();
        let Some(seat) = state.seat_of_link(generation) else {
            return Flow::Leave;
        };
        if change(&mut state.room, seat) {
            state.broadcast(shared, None);
        } else {
            let _ = outbox.send(&Message::Room(state.view(shared, seat)));
        }
        Flow::Go
    };
    match message {
        Message::PickDeck { deck } => change(&|room, seat| room.pick_deck(seat, &deck)),
        Message::Ready(ready) => change(&|room, seat| room.ready(seat, ready)),
        Message::Rename { name } => change(&|room, seat| room.rename(seat, &name)),
        Message::Leave => {
            let mut state = shared.lock();
            if let Some(seat) = state.seat_of_link(generation)
                && state.room.vacate(seat)
            {
                state.links[usize::from(seat)] = None;
                state.broadcast(shared, None);
            }
            Flow::Leave
        }
        Message::Command { n, command } => {
            let (seat, game) = {
                let state = shared.lock();
                let Some(seat) = state.seat_of_link(generation) else {
                    return Flow::Leave;
                };
                let game = match state.room.state() {
                    RoomState::Playing { session } => Some(session),
                    RoomState::Gathering | RoomState::Over => None,
                };
                (seat, game)
            };
            let reply = answer(
                &shared.sessions,
                Seat::ALL[usize::from(seat)],
                game,
                &command,
            );
            let _ = outbox.send(&Message::Reply { n, reply });
            Flow::Go
        }
        Message::Hello { .. } => Flow::Bad("a guest said Hello twice"),
        Message::Welcome { .. }
        | Message::Refused(_)
        | Message::Room(_)
        | Message::Reply { .. }
        | Message::Update(_)
        | Message::Ping { .. }
        | Message::Pong { .. } => Flow::Bad("a guest sent a message only a host sends"),
    }
}

fn close(outbox: &Outbox<Message>, reason: &str) {
    vellum_session::journal::warn("multiplayer", reason, serde_json::json!({}));
    outbox.close();
}

fn warn(what: &str, error: &dyn std::fmt::Display) {
    vellum_session::journal::warn(
        "multiplayer",
        what,
        serde_json::json!({ "error": error.to_string() }),
    );
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
