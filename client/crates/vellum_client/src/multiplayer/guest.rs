//! The guest's session: a game that another player's app hosts.
//!
//! The host's app runs the only engine. A guest's app starts no game and saves no replay: it
//! shows the views the host sends for the guest's own seat and sends the host that seat's
//! commands. [`Remote`] answers the frame thread's commands as `Live` does, by sending each
//! one with a seat command equivalent to the host and waiting for the host's reply. It
//! refuses the rest, such as starting a game, without asking the host.
//!
//! One thread per join ([`reader`]) dials the host and reads its messages, so the session thread
//! answers other commands meanwhile. Until the host's first `Welcome` it dials every
//! [`Timing::retry`] for [`Timing::first`] and then fails the join (`Input::Joining`), and
//! `SessionCommand::CancelJoin` stops it. A `Welcome` or `Room` becomes
//! `Input::Room`, an `Update` becomes `Input::Update`, and a `Refused` becomes a failure
//! notice, after which the guest does not try again. When the link drops, the room shows the
//! guest disconnected, and the thread dials the host again every [`Timing::retry`] for
//! [`Timing::window`], then every [`Timing::slow`] with no end. When the window passes it shows
//! a notice once, and the game view stays. Only leaving the game or a refusal stops the dialing.
//!
//! The last invite and the host's name are kept in `<data>/multiplayer/last.json` when the
//! host welcomes the guest, so that the Multiplayer page can offer to rejoin.

mod reader;

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use crate::cards::CardFeed;
use app_client::command::{Reply, SessionCommand, SessionError};
use app_client::{Input, JoinFailure, JoinState};
use serde::{Deserialize, Serialize};
use vellum_host::{Handle, Inbox, spawn_named};
use vellum_link::{Beat, Invite, Link, LinkError, Outbox, PING_INTERVAL, Pings};
use vellum_protocol::ipc::{
    CancelRequest, ConcedeRequest, DelegateRequest, PassOnRequest, SetStopsRequest, UndoRequest,
};
use vellum_protocol::multiplayer::{Message, SeatCommand, SeatReply};

use super::attempt::{Attempt, Kind};
use reader::{Answer, Event, Reader};

/// Opens a link to the host an invite names, authenticated with this install's guest key.
/// It tells the attempt each stage it reaches.
pub type Dial = Box<dyn FnMut(&Invite, &Attempt) -> Result<Box<dyn Link>, LinkError> + Send>;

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
    /// How long a join waits for the host's `Welcome`, dialing every `retry`, before it fails.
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
    pub(super) module_versions: &'static [(&'static str, &'static str)],
    /// The index of this app's home relay, which its `Hello` tells the host.
    home_relay: Box<dyn Fn() -> Option<u8> + Send>,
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
            module_versions: &[],
            home_relay: Box::new(|| None),
        }
    }

    /// The same guest, whose `Hello` names the home relay that `home_relay` returns, so that the
    /// host can search for this app there later.
    #[must_use]
    pub fn with_home_relay(mut self, home_relay: impl Fn() -> Option<u8> + Send + 'static) -> Self {
        self.home_relay = Box::new(home_relay);
        self
    }

    /// The index of this app's home relay, if it has one now.
    fn home_relay(&self) -> Option<u8> {
        (self.home_relay)()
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

/// Where a join stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    /// The host has not welcomed the guest yet.
    Joining,
    /// The host has welcomed the guest, who is connected or reconnecting.
    Joined,
    /// The join failed or was cancelled, or the host refused the guest.
    Over,
}

/// The stage of one join, shared by the session, the thread that reads the host's messages and
/// the console. Whoever moves it out of `Stage::Joining` tells the client how the join ended,
/// so a join that ends as the player cancels it is reported once.
struct Phase(Mutex<Stage>);

impl Phase {
    fn is(&self, stage: Stage) -> bool {
        *lock(&self.0) == stage
    }

    /// Moves from stage `from` to `to`. False, changing nothing, at any other stage.
    fn advance(&self, from: Stage, to: Stage) -> bool {
        let mut stage = lock(&self.0);
        let moves = *stage == from;
        if moves {
            *stage = to;
        }
        moves
    }
}

/// Tells the client that the join `attempt` failed, and records why.
pub(super) fn join_failed(
    inbox: &Inbox,
    attempt: &Attempt,
    failure: JoinFailure,
    error: Option<&LinkError>,
) {
    let outcome = match failure {
        JoinFailure::BadInvite => "bad invite",
        JoinFailure::Offline => "offline",
        JoinFailure::NoAnswer => "no answer",
    };
    attempt.finish(outcome, None, error);
    inbox.send(Input::Joining(JoinState::Failed(failure)));
}

/// The guest's session. It answers commands through the host while it is joined to a game.
pub struct Remote {
    inbox: Inbox,
    guest: Arc<Mutex<Guest>>,
    modes: crate::session::ModeFactory,
    /// The invite `begin` joins, if any.
    invite: Option<Invite>,
    joined: Option<Joined>,
    /// The number of the next command sent to the host.
    next: u64,
    /// Shows the console whether this session is joined.
    watch: JoinedWatch,
    /// The feed of this app's own games, which forgets what the client was given once the
    /// joined game's cards replace it.
    local: Option<CardFeed>,
    /// What the player pressed, which the next join is recorded as.
    kind: Kind,
}

/// Whether a guest session is joined to a game another player's app hosts, read by threads
/// that have no access to the session, such as the console's: a guest's console refuses to
/// rewind or resume, because only the host's app runs the game.
#[derive(Clone, Default)]
pub struct JoinedWatch(Arc<Mutex<Option<Arc<Phase>>>>);

impl JoinedWatch {
    /// Whether the session is joined, connected or reconnecting.
    #[must_use]
    pub fn is_joined(&self) -> bool {
        lock(&self.0)
            .as_ref()
            .is_some_and(|phase| phase.is(Stage::Joined))
    }

    /// Whether a join is in progress, or the session is joined.
    pub(crate) fn is_busy(&self) -> bool {
        lock(&self.0)
            .as_ref()
            .is_some_and(|phase| !phase.is(Stage::Over))
    }

    /// Records the join whose stage `phase` holds, or with `None` that there is none.
    fn set(&self, phase: Option<Arc<Phase>>) {
        *lock(&self.0) = phase;
    }
}

/// A game this guest is joining or has joined, and the thread that dials the host and reads its
/// messages.
struct Joined {
    /// Where commands go, or `None` while the link is down.
    outbox: Arc<Mutex<Option<Outbox<Message>>>>,
    answers: Receiver<Answer>,
    /// Moved by the reading thread before it tells the client of the change, so whoever handles
    /// the room or the notice already sees the session as joined or no longer joined.
    phase: Arc<Phase>,
    /// Sending `Event::Stop` (or dropping it) tells the reading thread to stop dialing.
    stop: Option<Sender<Event>>,
    thread: Option<Handle<()>>,
    watch: JoinedWatch,
    attempt: Arc<Attempt>,
}

impl Joined {
    /// Ends the join if it is still in progress, without waiting for its thread, which from then
    /// on tells the client nothing. False, doing nothing, once the join has ended.
    fn abandon(&mut self) -> bool {
        if !self.phase.advance(Stage::Joining, Stage::Over) {
            return false;
        }
        self.attempt.finish("cancelled", None, None);
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(Event::Stop);
        }
        // The host may have seated the guest already, and keeps the seat of one whose link only
        // drops. Saying `Leave` can wait on the network, so nothing waits for it.
        if let Some(outbox) = lock(&self.outbox).take() {
            spawn_named("multiplayer-leave", move || {
                let _ = outbox.finish(&Message::Leave);
            });
        }
        self.thread = None;
        true
    }
}

impl Drop for Joined {
    fn drop(&mut self) {
        self.watch.set(None);
        self.abandon();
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
            modes: crate::session::ModeFactory::default(),
            invite: None,
            joined: None,
            next: 0,
            watch: JoinedWatch::default(),
            local: None,
            kind: Kind::default(),
        }
    }

    /// The same session with the game rules of `modes` installed. The host admits a guest to a
    /// game of a module only if the guest names the same version of it.
    #[must_use]
    pub fn with_modes(mut self, modes: crate::session::ModeFactory) -> Self {
        self.guest
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .module_versions = modes.module_versions;
        self.modes = modes;
        self
    }

    /// The same session, whose joins are recorded as `kind`.
    pub(super) fn pressed(mut self, kind: Kind) -> Self {
        self.kind = kind;
        self
    }

    /// The same session, which shows whether it is joined through `watch`.
    #[must_use]
    pub fn watched(mut self, watch: JoinedWatch) -> Self {
        self.watch = watch;
        self
    }

    /// The same session, which makes `local` forget what the client was given when the host
    /// welcomes the guest, because the joined game's cards then replace the client's face list.
    #[must_use]
    pub fn replacing(mut self, local: CardFeed) -> Self {
        self.local = Some(local);
        self
    }

    /// The same session, which joins the game `invite` names on `begin`.
    #[must_use]
    pub fn joining(mut self, invite: Invite) -> Self {
        self.invite = Some(invite);
        self
    }

    /// Whether the host has welcomed this session to a game, connected or reconnecting.
    #[must_use]
    pub fn is_joined(&self) -> bool {
        self.joined.as_ref().is_some_and(|joined| {
            joined.phase.is(Stage::Joined)
                && joined.thread.as_ref().is_some_and(|t| !t.is_finished())
        })
    }

    /// Starts to join the game `invite` names, leaving any game joined before and replacing any
    /// join in progress. The dialing runs on the reading thread, which tells the client how it
    /// ends.
    fn join(&mut self, invite: Invite) {
        self.joined = None;
        self.inbox.send(Input::Joining(JoinState::Connecting));
        // Every dial of this press of Join, the redials too, says the same `attempt`.
        let attempt = Arc::new(Attempt::start(self.kind));
        let (stop, stopped) = mpsc::channel();
        let (answers_in, answers) = mpsc::channel();
        let outbox = Arc::new(Mutex::new(None));
        let phase = Arc::new(Phase(Mutex::new(Stage::Joining)));
        let reader = Reader {
            inbox: self.inbox.clone(),
            // Each join starts a feed afresh, so a game played before does not leave its faces.
            cards: CardFeed::new(self.inbox.clone()),
            local: self.local.clone(),
            guest: Arc::clone(&self.guest),
            invite,
            attempt: Arc::clone(&attempt),
            outbox: Arc::clone(&outbox),
            answers: answers_in,
            phase: Arc::clone(&phase),
            stopped,
            stop: stop.clone(),
            room: None,
            modes: self.modes,
            table: None,
            first: None,
        };
        let thread = spawn_named("multiplayer-guest", move || reader.run());
        self.watch.set(Some(Arc::clone(&phase)));
        self.joined = Some(Joined {
            outbox,
            answers,
            phase,
            stop: Some(stop),
            thread: Some(thread),
            watch: self.watch.clone(),
            attempt,
        });
    }

    /// Stops the join in progress, if there is one. A host that has already welcomed the guest
    /// keeps them: the client is shown that room.
    fn cancel_join(&mut self) {
        if self.joined.as_mut().is_some_and(Joined::abandon) {
            self.joined = None;
            self.inbox.send(Input::Joining(JoinState::Cancelled));
        }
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
        if let Some(invite) = self.invite {
            self.join(invite);
        }
    }

    fn run(&mut self, command: SessionCommand) -> Reply {
        let Some(seat) = seat_command(&command) else {
            return match command {
                SessionCommand::Join { invite, .. } => {
                    match Invite::parse(&invite) {
                        Ok(invite) => self.join(invite),
                        Err(error) => {
                            self.joined = None;
                            let attempt = Attempt::start(self.kind);
                            let failure = JoinFailure::BadInvite;
                            join_failed(&self.inbox, &attempt, failure, Some(&error));
                        }
                    }
                    Reply::Done(Ok(()))
                }
                SessionCommand::CancelJoin => {
                    self.cancel_join();
                    Reply::Done(Ok(()))
                }
                SessionCommand::PickDeck(deck) => {
                    Reply::Done(self.tell(&Message::PickDeck { deck }))
                }
                SessionCommand::PickSupplement(supplement) => {
                    Reply::Done(self.tell(&Message::PickSupplement { supplement }))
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
            Ok(SeatReply::Sideboard(result)) => Reply::Sideboard(result),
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
        SessionCommand::SubmitSideboard(request) => SeatCommand::SubmitSideboard(request.clone()),
        SessionCommand::Choose(request) => SeatCommand::Choose(*request),
        SessionCommand::Click(request) => SeatCommand::Click(*request),
        &SessionCommand::Cancel(decision) => SeatCommand::Cancel(CancelRequest { decision }),
        &SessionCommand::Undo(decision) => SeatCommand::Undo(UndoRequest { decision }),
        SessionCommand::Shortcut(request) => SeatCommand::Shortcut(request.clone()),
        &SessionCommand::RespondShortcut(request) => SeatCommand::Respond(request),
        &SessionCommand::CancelProposal(request) => SeatCommand::CancelProposal(request),
        &SessionCommand::PassOn(decision) => SeatCommand::PassOn(PassOnRequest { decision }),
        &SessionCommand::Delegate(decision) => SeatCommand::Delegate(DelegateRequest { decision }),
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
        | SessionCommand::PickSupplement(_)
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
        SessionCommand::SubmitSideboard(_) => {
            Reply::Sideboard(Err(vellum_protocol::match_play::SideboardError::Session {
                error,
            }))
        }
        SessionCommand::Click(_) => Reply::Click(Err(error)),
        SessionCommand::Choose(request) => decided(request.decision, error),
        SessionCommand::Shortcut(request) => decided(request.decision, error),
        &SessionCommand::Cancel(decision)
        | &SessionCommand::Undo(decision)
        | &SessionCommand::Delegate(decision) => decided(decision, error),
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
        | SessionCommand::PickSupplement(_)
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

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
