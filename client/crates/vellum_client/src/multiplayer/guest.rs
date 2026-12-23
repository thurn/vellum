//! The guest's session: a game that another player's app hosts.
//!
//! The host's app runs the only engine. A guest's app starts no game and saves no replay: it
//! shows the views the host sends for the guest's own seat and sends the host that seat's
//! commands. [`Remote`] answers the frame thread's commands as `Live` does, by sending each
//! one with a seat command equivalent to the host and waiting for the host's reply. It
//! refuses the rest, such as starting a game, without asking the host.
//!
//! One thread per connection reads the host's messages. A `Welcome` or `Room` becomes
//! `Input::Room`, an `Update` becomes `Input::Update`, and a `Refused` becomes a failure
//! notice, after which the guest does not try again. When the link drops, the room shows the
//! guest disconnected, and the thread dials the host again every [`Timing::retry`] for
//! [`Timing::window`], then every [`Timing::slow`] with no end. When the window passes it shows
//! a notice once, and the game view stays. Only leaving the game or a refusal stops the dialing.
//!
//! The last invite and the host's name are kept in `<data>/multiplayer/last.json` when the
//! host welcomes the guest, so that the Multiplayer page can offer to rejoin.

use std::hash::{BuildHasher, RandomState};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use crate::cards::CardFeed;
use app_client::command::{Reply, SessionCommand, SessionError};
use app_client::{Failure, Input};
use serde::{Deserialize, Serialize};
use vellum_host::{Handle, Inbox, spawn_named};
use vellum_link::{Beat, Connection, Invite, Link, LinkError, Outbox, PING_INTERVAL, Pings};
use vellum_protocol::ipc::{
    CancelRequest, ConcedeRequest, PassOnRequest, SetStopsRequest, UndoRequest,
};
use vellum_protocol::multiplayer::{
    Message, Refusal, RoomState, RoomView, SeatCommand, SeatPlayer, SeatReply,
};

/// Opens a link to the host an invite names, authenticated with this install's guest key.
pub type Dial = Box<dyn FnMut(&Invite) -> Result<Box<dyn Link>, LinkError> + Send>;

/// The heartbeats of the multiplayer messages.
pub const PINGS: Pings<Message> = Pings {
    ping: |n| Message::Ping { n },
    pong: |n| Message::Pong { n },
    read: |message| match message {
        Message::Ping { n } => Some(Beat::Ping(*n)),
        Message::Pong { n } => Some(Beat::Pong(*n)),
        _ => None,
    },
};

/// How a guest waits on its host. Tests shorten these.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    /// How long a join dials the host before it fails. Nothing reads it yet: a join dials once.
    pub first: Duration,
    /// How long after a failed dial the guest dials again.
    pub retry: Duration,
    /// How long after the link drops the guest dials every `retry` before it shows the notice
    /// that the host is lost and slows to `slow`.
    pub window: Duration,
    /// How long after a failed dial the guest dials again once the window has passed.
    pub slow: Duration,
    /// How often each side pings the other ([`PING_INTERVAL`]).
    pub ping: Duration,
    /// How long a command waits for the host's reply before it counts as refused.
    pub reply: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            first: Duration::from_secs(30),
            retry: Duration::from_secs(2),
            window: Duration::from_secs(120),
            slow: Duration::from_secs(15),
            ping: PING_INTERVAL,
            reply: Duration::from_secs(30),
        }
    }
}

/// What a guest needs besides the invite.
pub struct Guest {
    /// The player's name, which the host shows on the guest's seat.
    pub name: String,
    /// The running release commit, or `None` in a development build.
    pub version: Option<String>,
    /// The data folder that `multiplayer/last.json` is written in, if any.
    pub data: Option<PathBuf>,
    /// Shared so a dial in progress on its own thread never holds the guest's lock.
    pub dial: Arc<Mutex<Dial>>,
    pub timing: Timing,
}

impl Guest {
    /// A guest named `name` that dials with `dial`, with this build's release commit and the
    /// default timing.
    #[must_use]
    pub fn new(name: String, data: Option<PathBuf>, dial: Dial) -> Self {
        Self {
            name,
            version: option_env!("VELLUM_COMMIT").map(str::to_owned),
            data,
            dial: Arc::new(Mutex::new(dial)),
            timing: Timing::default(),
        }
    }
}

/// The last game this install joined, which the Multiplayer page offers to rejoin and the main
/// menu's Continue goes back to while it is not over.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Last {
    /// The invite's code.
    pub invite: String,
    /// The host's name.
    pub host: String,
    /// When `last.json` was last written, in UTC RFC 3339 (`vellum_session::journal::utc`),
    /// which Continue compares with the other games the player left. A file from before it was
    /// kept reads as the file's modification time.
    #[serde(default)]
    pub updated: String,
    /// Whether there is nothing to go back to: the room's game ended and the host has not
    /// played again, or the host refused this guest. A file from before it was kept reads as
    /// not over.
    #[serde(default)]
    pub over: bool,
}

impl Last {
    /// `<data>/multiplayer/last.json`.
    #[must_use]
    pub fn path(data: &Path) -> PathBuf {
        data.join("multiplayer").join("last.json")
    }

    /// The game kept in `data`, if one is and it can be read.
    #[must_use]
    pub fn read(data: &Path) -> Option<Self> {
        let text = std::fs::read(Self::path(data)).ok()?;
        let mut last: Self = serde_json::from_slice(&text).ok()?;
        if last.updated.is_empty() {
            last.updated = super::modified(&Self::path(data));
        }
        Some(last)
    }

    /// Writes `last.json` in `data`, stamped with the time now (`updated`), through a partial
    /// file so that a crash leaves the previous one.
    fn write(&mut self, data: &Path) -> std::io::Result<()> {
        self.updated = vellum_session::journal::utc(std::time::SystemTime::now());
        let path = Self::path(data);
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let partial = path.with_extension("json.partial");
        std::fs::write(&partial, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(partial, path)
    }
}

/// What the reading thread tells the command that waits for a reply.
enum Answer {
    Reply(u64, SeatReply),
    /// The link dropped, so no reply to a command sent before it will come.
    Down,
}

/// What the reading thread waits for while the link is down.
enum Event {
    /// The session left the game.
    Stop,
    /// A dial on its own thread finished.
    Dialed(Result<Connection<Message>, SessionError>),
}

/// The guest's session. It answers commands through the host while it is joined to a game.
pub struct Remote {
    inbox: Inbox,
    guest: Arc<Mutex<Guest>>,
    /// The invite `begin` joins, if any.
    invite: Option<Invite>,
    joined: Option<Joined>,
    /// The number of the next command sent to the host.
    next: u64,
    /// Shows the console whether this session is joined.
    watch: JoinedWatch,
}

/// Whether a guest session is joined to a game another player's app hosts, read by threads
/// that have no access to the session, such as the console's: a guest's console refuses to
/// rewind or resume, because only the host's app runs the game.
#[derive(Clone, Default)]
pub struct JoinedWatch(Arc<Mutex<Option<Arc<AtomicBool>>>>);

impl JoinedWatch {
    /// Whether the session is joined, connected or reconnecting.
    #[must_use]
    pub fn is_joined(&self) -> bool {
        lock(&self.0)
            .as_ref()
            .is_some_and(|over| !over.load(Ordering::SeqCst))
    }

    /// Records the joined game whose end `over` marks, or with `None` that none is joined.
    fn set(&self, over: Option<Arc<AtomicBool>>) {
        *lock(&self.0) = over;
    }
}

/// A game this guest has joined, and the thread that reads the host's messages.
struct Joined {
    /// Where commands go, or `None` while the link is down.
    outbox: Arc<Mutex<Option<Outbox<Message>>>>,
    answers: Receiver<Answer>,
    /// Set by the reading thread before it raises the notice that ends the game (the host
    /// refused the guest, or stayed out of reach past the window), so whoever handles the
    /// notice already sees the session as no longer joined.
    over: Arc<AtomicBool>,
    /// Sending `Event::Stop` (or dropping it) tells the reading thread to stop dialing.
    stop: Option<Sender<Event>>,
    thread: Option<Handle<()>>,
    watch: JoinedWatch,
}

impl Drop for Joined {
    fn drop(&mut self) {
        self.watch.set(None);
        // A dial may still be running on its own thread, so send the stop explicitly: the
        // reading thread hears it at once and drops the connection that dial hands back.
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(Event::Stop);
        }
        if let Some(outbox) = lock(&self.outbox).take() {
            outbox.close();
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Remote {
    /// A guest session that sends what it receives to `inbox` and joins a game on
    /// `SessionCommand::Join`.
    #[must_use]
    pub fn new(guest: Guest, inbox: Inbox) -> Self {
        Self {
            inbox,
            guest: Arc::new(Mutex::new(guest)),
            invite: None,
            joined: None,
            next: 0,
            watch: JoinedWatch::default(),
        }
    }

    /// The same session, which shows whether it is joined through `watch`.
    #[must_use]
    pub fn watched(mut self, watch: JoinedWatch) -> Self {
        self.watch = watch;
        self
    }

    /// The same session, which joins the game `invite` names on `begin`.
    #[must_use]
    pub fn joining(mut self, invite: Invite) -> Self {
        self.invite = Some(invite);
        self
    }

    /// Whether this session has joined a game, connected or reconnecting.
    #[must_use]
    pub fn is_joined(&self) -> bool {
        self.joined.as_ref().is_some_and(|joined| {
            !joined.over.load(Ordering::SeqCst)
                && joined.thread.as_ref().is_some_and(|t| !t.is_finished())
        })
    }

    /// Dials the host `invite` names and says hello, leaving any game joined before.
    fn join(&mut self, invite: Invite) -> Result<(), SessionError> {
        self.joined = None;
        // Every dial of this press of Join, the redials too, says the same `attempt`.
        let attempt = format!("{:08x}", RandomState::new().hash_one(()) as u32);
        let connection = connect(&self.guest, &invite, &attempt)?;
        let (stop, stopped) = mpsc::channel();
        let stop_in = stop.clone();
        let outbox = Arc::new(Mutex::new(Some(connection.outbox())));
        let (answers_in, answers) = mpsc::channel();
        let over = Arc::new(AtomicBool::new(false));
        let reader = Reader {
            inbox: self.inbox.clone(),
            // Each join starts a feed afresh, so a game played before does not leave its faces.
            cards: CardFeed::new(self.inbox.clone()),
            guest: Arc::clone(&self.guest),
            invite,
            attempt,
            outbox: Arc::clone(&outbox),
            answers: answers_in,
            over: Arc::clone(&over),
            stopped,
            stop: stop_in,
            room: None,
        };
        let thread = spawn_named("multiplayer-guest", move || reader.run(connection));
        self.watch.set(Some(Arc::clone(&over)));
        self.joined = Some(Joined {
            outbox,
            answers,
            over,
            stop: Some(stop),
            thread: Some(thread),
            watch: self.watch.clone(),
        });
        Ok(())
    }

    /// Sends the host `message`, which it answers with the room rather than a reply.
    fn tell(&self, message: &Message) -> Result<(), SessionError> {
        let joined = self.joined.as_ref().ok_or(SessionError::Disconnected)?;
        let outbox = lock(&joined.outbox)
            .clone()
            .ok_or(SessionError::Disconnected)?;
        outbox.send(message).map_err(|_| SessionError::Disconnected)
    }

    /// Sends `command` to the host and waits for its reply, or for the link to drop.
    fn ask(&mut self, command: SeatCommand) -> Result<SeatReply, SessionError> {
        let joined = self.joined.as_ref().ok_or(SessionError::Disconnected)?;
        // An answer still queued is to a command that has already given up.
        while joined.answers.try_recv().is_ok() {}
        let n = self.next;
        self.next += 1;
        let outbox = lock(&joined.outbox)
            .clone()
            .ok_or(SessionError::Disconnected)?;
        outbox
            .send(&Message::Command { n, command })
            .map_err(|_| SessionError::Disconnected)?;
        let wait = lock(&self.guest).timing.reply;
        let deadline = Instant::now() + wait;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match joined.answers.recv_timeout(left) {
                Ok(Answer::Reply(m, reply)) if m == n => return Ok(reply),
                Ok(Answer::Reply(..)) => {}
                Ok(Answer::Down) | Err(_) => return Err(SessionError::Disconnected),
            }
        }
    }
}

impl crate::session::Session for Remote {
    fn begin(&mut self) {
        if let Some(invite) = self.invite
            && let Err(error) = self.join(invite)
        {
            vellum_session::journal::warn(
                "multiplayer",
                "the host could not be reached",
                serde_json::json!({ "error": error.to_string() }),
            );
            self.inbox.send(Input::Failure(Failure::HostLost));
        }
    }

    fn run(&mut self, command: SessionCommand) -> Reply {
        let Some(seat) = seat_command(&command) else {
            return match command {
                SessionCommand::Join { invite, .. } => Reply::Done(
                    Invite::parse(&invite)
                        .map_err(|_| SessionError::BadInvite)
                        .and_then(|invite| self.join(invite)),
                ),
                SessionCommand::PickDeck(deck) => {
                    Reply::Done(self.tell(&Message::PickDeck { deck }))
                }
                SessionCommand::Ready(ready) => Reply::Done(self.tell(&Message::Ready(ready))),
                SessionCommand::Rename(name) => Reply::Done(self.tell(&Message::Rename { name })),
                SessionCommand::LeaveRoom => {
                    let told = self.tell(&Message::Leave);
                    self.joined = None;
                    Reply::Done(told)
                }
                command => refused(&command, SessionError::NotHost),
            };
        };
        match self.ask(seat) {
            Ok(SeatReply::Click(result)) => Reply::Click(result),
            Ok(SeatReply::DecisionAction { decision, result }) => {
                Reply::DecisionAction { decision, result }
            }
            Ok(SeatReply::Done(result)) => Reply::Done(result),
            Err(error) => refused(&command, error),
        }
    }

    fn end(&mut self) {
        self.joined = None;
    }
}

/// The seat command `command` is, or `None` for one only the host's app may give.
fn seat_command(command: &SessionCommand) -> Option<SeatCommand> {
    Some(match command {
        SessionCommand::Choose(request) => SeatCommand::Choose(*request),
        SessionCommand::Click(request) => SeatCommand::Click(*request),
        &SessionCommand::Cancel(decision) => SeatCommand::Cancel(CancelRequest { decision }),
        &SessionCommand::Undo(decision) => SeatCommand::Undo(UndoRequest { decision }),
        SessionCommand::Shortcut(request) => SeatCommand::Shortcut(request.clone()),
        &SessionCommand::RespondShortcut(request) => SeatCommand::Respond(request),
        &SessionCommand::CancelProposal(request) => SeatCommand::CancelProposal(request),
        &SessionCommand::PassOn(decision) => SeatCommand::PassOn(PassOnRequest { decision }),
        &SessionCommand::SetStops(session, stops) => {
            SeatCommand::SetStops(SetStopsRequest { session, stops })
        }
        &SessionCommand::Concede(session) => SeatCommand::Concede(ConcedeRequest { session }),
        SessionCommand::Start(_)
        | SessionCommand::Resume
        | SessionCommand::Join { .. }
        | SessionCommand::OpenRoom(_)
        | SessionCommand::Rejoin { .. }
        | SessionCommand::ResumeRoom
        | SessionCommand::CancelJoin
        | SessionCommand::SeatAgent { .. }
        | SessionCommand::AddSeat { .. }
        | SessionCommand::RemoveSeat(_)
        | SessionCommand::Rename(_)
        | SessionCommand::StartRoom
        | SessionCommand::PlayAgain
        | SessionCommand::LetAgentPlay(_)
        | SessionCommand::ReopenSeat(_)
        | SessionCommand::PickDeck(_)
        | SessionCommand::Ready(_)
        | SessionCommand::LeaveRoom
        | SessionCommand::WatchLobbies(_)
        | SessionCommand::PlaygroundFind(_)
        | SessionCommand::PlaygroundExamples(_)
        | SessionCommand::PlaygroundStart { .. } => return None,
    })
}

/// The reply that refuses `command` for `error`, in the form a local session answers it.
fn refused(command: &SessionCommand, error: SessionError) -> Reply {
    match command {
        SessionCommand::Click(_) => Reply::Click(Err(error)),
        SessionCommand::Choose(request) => decided(request.decision, error),
        SessionCommand::Shortcut(request) => decided(request.decision, error),
        &SessionCommand::Cancel(decision) | &SessionCommand::Undo(decision) => {
            decided(decision, error)
        }
        SessionCommand::Start(_) | SessionCommand::StartRoom => Reply::Started(Err(error)),
        SessionCommand::PlaygroundFind(text) => Reply::PlaygroundFound(text.clone(), None),
        SessionCommand::PlaygroundExamples(_) => Reply::PlaygroundExamples(Err(error.to_string())),
        SessionCommand::PlaygroundStart { .. } => Reply::PlaygroundStarted(Err(error.to_string())),
        SessionCommand::PassOn(_)
        | SessionCommand::RespondShortcut(_)
        | SessionCommand::CancelProposal(_)
        | SessionCommand::SetStops(..)
        | SessionCommand::Concede(_)
        | SessionCommand::Resume
        | SessionCommand::Join { .. }
        | SessionCommand::OpenRoom(_)
        | SessionCommand::Rejoin { .. }
        | SessionCommand::ResumeRoom
        | SessionCommand::CancelJoin
        | SessionCommand::SeatAgent { .. }
        | SessionCommand::AddSeat { .. }
        | SessionCommand::RemoveSeat(_)
        | SessionCommand::Rename(_)
        | SessionCommand::PlayAgain
        | SessionCommand::LetAgentPlay(_)
        | SessionCommand::ReopenSeat(_)
        | SessionCommand::PickDeck(_)
        | SessionCommand::Ready(_)
        | SessionCommand::LeaveRoom
        | SessionCommand::WatchLobbies(_) => Reply::Done(Err(error)),
    }
}

fn decided(decision: vellum_protocol::DecisionId, error: SessionError) -> Reply {
    Reply::DecisionAction {
        decision,
        result: Err(error),
    }
}

/// Dials the host `invite` names and sends `Hello`. The guest's lock is held only to read its
/// settings, never while the dial runs.
fn connect(
    guest: &Mutex<Guest>,
    invite: &Invite,
    attempt: &str,
) -> Result<Connection<Message>, SessionError> {
    let (dial, ping, hello) = {
        let guest = lock(guest);
        let hello = Message::Hello {
            wire: vellum_protocol::WIRE_HASH.to_owned(),
            version: guest.version.clone(),
            name: guest.name.clone(),
            attempt: attempt.to_owned(),
            relay: None,
        };
        (Arc::clone(&guest.dial), guest.timing.ping, hello)
    };
    let link = (lock(&dial))(invite).map_err(|_| SessionError::Disconnected)?;
    let connection = Connection::new(link, PINGS, ping).map_err(|_| SessionError::Disconnected)?;
    connection
        .outbox()
        .send(&hello)
        .map_err(|_| SessionError::Disconnected)?;
    Ok(connection)
}

/// The thread that reads the host's messages, and dials again when the link drops.
struct Reader {
    inbox: Inbox,
    /// Gives the client the records of the cards each view names. A guest knows no decklists,
    /// so it feeds by name; the host's views are the only source of what the cards are.
    cards: CardFeed,
    guest: Arc<Mutex<Guest>>,
    invite: Invite,
    /// The `attempt` of the `Hello` of every dial.
    attempt: String,
    outbox: Arc<Mutex<Option<Outbox<Message>>>>,
    answers: Sender<Answer>,
    /// Set before the notice that ends the game, as `Joined::over` says.
    over: Arc<AtomicBool>,
    /// Disconnects when the session leaves the game.
    stopped: Receiver<Event>,
    /// A sender into `stopped`, which a dial thread hands its connection back on.
    stop: Sender<Event>,
    /// The room as the host last showed it.
    room: Option<RoomView>,
}

impl Reader {
    fn run(mut self, mut connection: Connection<Message>) {
        loop {
            match self.read(&mut connection) {
                Ok(()) => return,
                Err(error) => {
                    drop(connection);
                    lock(&self.outbox).take();
                    let _ = self.answers.send(Answer::Down);
                    if self.leaving() {
                        return;
                    }
                    vellum_session::journal::warn(
                        "multiplayer",
                        "the link to the host dropped",
                        serde_json::json!({ "error": error.to_string() }),
                    );
                    let Some(next) = self.redial() else {
                        return;
                    };
                    connection = next;
                }
            }
        }
    }

    /// Reads the host's messages until the host refuses the guest (`Ok`) or the link drops.
    fn read(&mut self, connection: &mut Connection<Message>) -> Result<(), LinkError> {
        loop {
            match connection.receive()? {
                Message::Welcome { seat: _, room } | Message::Room(room) => {
                    self.remember(&room);
                    self.show(room);
                }
                Message::Update(update) => {
                    // Without the records, every card of the view draws as the card back.
                    self.cards.give(*update);
                }
                Message::Reply { n, reply } => {
                    let _ = self.answers.send(Answer::Reply(n, reply));
                }
                Message::Refused(refusal) => {
                    self.over.store(true, Ordering::SeqCst);
                    self.refused();
                    self.inbox.send(Input::Failure(match refusal {
                        Refusal::Mismatch { .. } => Failure::VersionMismatch,
                        Refusal::Full => Failure::RoomFull,
                        Refusal::Started => Failure::GameStarted,
                    }));
                    return Ok(());
                }
                // What only a guest sends, or probe traffic, which a seated guest ignores.
                Message::Hello { .. }
                | Message::Probe { .. }
                | Message::Lobby(_)
                | Message::PickDeck { .. }
                | Message::Ready(_)
                | Message::Rename { .. }
                | Message::Leave
                | Message::Command { .. }
                | Message::Ping { .. }
                | Message::Pong { .. } => {}
            }
        }
    }

    fn show(&mut self, room: RoomView) {
        self.room = Some(room.clone());
        self.inbox.send(Input::Room(room));
    }

    /// Keeps the invite, the host's name and whether the room's game is over in `last.json`.
    fn remember(&self, room: &RoomView) {
        let Some(data) = lock(&self.guest).data.clone() else {
            return;
        };
        let host = room
            .seats
            .iter()
            .find_map(|seat| match &seat.player {
                SeatPlayer::Host { name } => Some(name.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let mut last = Last {
            invite: self.invite.code(),
            host: host.clone(),
            updated: String::new(),
            over: room.state == RoomState::Over,
        };
        if let Err(error) = last.write(&data) {
            vellum_session::journal::warn(
                "multiplayer",
                "the last invite could not be saved",
                serde_json::json!({ "error": error.to_string() }),
            );
        }
        if let Err(error) =
            super::peers::Peers::record(&data, self.invite.key, &host, Some(self.invite.relay))
        {
            vellum_session::journal::warn(
                "multiplayer",
                "the peer history could not be saved",
                serde_json::json!({ "error": error.to_string() }),
            );
        }
    }

    /// Marks the game in `last.json` over when it is the one whose host refused this guest, so
    /// that Continue no longer offers it.
    fn refused(&self) {
        let Some(data) = lock(&self.guest).data.clone() else {
            return;
        };
        let Some(mut last) = Last::read(&data).filter(|last| last.invite == self.invite.code())
        else {
            return;
        };
        last.over = true;
        if let Err(error) = last.write(&data) {
            vellum_session::journal::warn(
                "multiplayer",
                "the refused game could not be saved",
                serde_json::json!({ "error": error.to_string() }),
            );
        }
    }

    /// Shows the guest disconnected and dials every `retry` until the `window` has passed,
    /// when it shows the notice once and dials every `slow` with no end. `None` when the
    /// session leaves.
    fn redial(&mut self) -> Option<Connection<Message>> {
        if let Some(mut room) = self.room.take() {
            if let Some(seat) = room.seats.get_mut(usize::from(room.you)) {
                seat.connected = false;
            }
            self.show(room);
        }
        let timing = lock(&self.guest).timing;
        let deadline = Instant::now() + timing.window;
        let mut noticed = false;
        loop {
            if !noticed && Instant::now() >= deadline {
                noticed = true;
                self.inbox.send(Input::Failure(Failure::HostLost));
            }
            let wait = if noticed { timing.slow } else { timing.retry };
            match self.stopped.recv_timeout(wait) {
                Err(RecvTimeoutError::Timeout) => {}
                Ok(Event::Stop) | Err(RecvTimeoutError::Disconnected) => return None,
                Ok(Event::Dialed(_)) => continue,
            }
            // The dial runs on its own thread, so a slow one never keeps this thread from
            // hearing the stop. A connection that arrives after the stop is dropped with
            // the channel.
            let (guest, invite, done) = (Arc::clone(&self.guest), self.invite, self.stop.clone());
            let attempt = self.attempt.clone();
            spawn_named("multiplayer-dial", move || {
                let _ = done.send(Event::Dialed(connect(&guest, &invite, &attempt)));
            });
            match self.stopped.recv() {
                Ok(Event::Dialed(Ok(connection))) => {
                    *lock(&self.outbox) = Some(connection.outbox());
                    return Some(connection);
                }
                Ok(Event::Dialed(Err(_))) => {}
                Ok(Event::Stop) | Err(_) => return None,
            }
        }
    }

    /// Whether the session has left the game, so a dropped link is not dialed again.
    fn leaving(&self) -> bool {
        matches!(
            self.stopped.try_recv(),
            Ok(Event::Stop) | Err(mpsc::TryRecvError::Disconnected)
        )
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
