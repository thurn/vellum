//! The thread of one join: it dials the host, reads the host's messages, and dials again when
//! the link drops or, before the host's first `Welcome`, when a dial fails.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use app_client::{Failure, Input, JoinFailure};
use vellum_host::{Inbox, spawn_named};
use vellum_link::{Connection, HANDSHAKE_TIMEOUT, Invite, LinkError, Outbox, PeerInfo};
use vellum_protocol::multiplayer::{Message, Refusal, RoomState, RoomView, SeatPlayer, SeatReply};

use super::super::attempt::{self, Attempt, Stage as Step};
use super::super::links::peer_link;
use super::super::peers::Peers;
use super::{Guest, Last, PINGS, Phase, Stage, join_failed, lock};
use crate::cards::CardFeed;

/// The name of the host of `room`.
fn host_name(room: &RoomView) -> String {
    (room.seats.iter())
        .find_map(|seat| match &seat.player {
            SeatPlayer::Host { name } => Some(name.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

/// What the reading thread tells the command that waits for a reply.
pub(super) enum Answer {
    Reply(u64, SeatReply),
    /// The link dropped, so no reply to a command sent before it will come.
    Down,
}

/// What the reading thread waits for while the link is down.
pub(super) enum Event {
    /// The session left the game.
    Stop,
    /// A dial on its own thread finished.
    Dialed(Result<Connection<Message>, LinkError>),
}

/// How a wait of the reading thread ended.
enum Heard {
    Stop,
    Dialed(Result<Connection<Message>, LinkError>),
    /// The time it was to wait passed.
    Waited,
    /// The time the join had for the host's `Welcome` passed.
    Late,
}

/// A join whose host has not welcomed the guest yet.
pub(super) struct First {
    /// When the join fails ([`super::Timing::first`]).
    deadline: Instant,
    /// Whether a dial has started, so that the next one waits [`super::Timing::retry`].
    dialed: bool,
    /// Whether any dial got further than looking for a relay, so that the app is not offline.
    reached: bool,
    /// Why the last try failed.
    error: Option<LinkError>,
}

impl First {
    fn left(&self) -> Duration {
        self.deadline.saturating_duration_since(Instant::now())
    }

    fn failed(&mut self, error: LinkError) {
        self.reached |= error != LinkError::NoRelay;
        self.error = Some(error);
    }
}

/// Dials the host `invite` names. The guest's lock is held only to read its settings, never
/// while the dial runs.
fn connect(
    guest: &Mutex<Guest>,
    invite: &Invite,
    attempt: &Attempt,
) -> Result<Connection<Message>, LinkError> {
    let (dial, ping) = {
        let guest = lock(guest);
        (Arc::clone(&guest.dial), guest.timing.ping)
    };
    attempt.dialing();
    let link = (lock(&dial))(invite, attempt)?;
    Connection::new(link, PINGS, ping)
}

/// Tells the host, which has been sent a `Hello`, that the guest is not coming after all, so that
/// it frees the seat. The session may be saying it too, and then this waits for nothing.
fn leave(connection: &Connection<Message>) {
    let _ = connection.outbox().finish(&Message::Leave);
}

/// The thread that dials the host and reads its messages.
pub(super) struct Reader {
    pub(super) inbox: Inbox,
    /// Gives the client the records of the cards each view names. A guest knows no decklists,
    /// so it feeds by name; the host's views are the only source of what the cards are.
    pub(super) cards: CardFeed,
    /// The feed of this app's own games ([`super::Remote::replacing`]).
    pub(super) local: Option<CardFeed>,
    pub(super) guest: Arc<Mutex<Guest>>,
    pub(super) invite: Invite,
    /// The press of Join that every dial and `Hello`, the redials too, belongs to.
    pub(super) attempt: Arc<Attempt>,
    pub(super) outbox: Arc<Mutex<Option<Outbox<Message>>>>,
    pub(super) answers: Sender<Answer>,
    /// Moved before the client is told of the change, as `Joined::phase` says.
    pub(super) phase: Arc<Phase>,
    /// Disconnects when the session leaves the game.
    pub(super) stopped: Receiver<Event>,
    /// A sender into `stopped`, which a dial thread hands its connection back on.
    pub(super) stop: Sender<Event>,
    /// The room as the host last showed it.
    pub(super) room: Option<RoomView>,
    pub(super) modes: crate::session::ModeFactory,
    pub(super) table: Option<&'static vellum_module_client::ClientRegistration>,
    /// The join in progress, from the start of `run` until the host's `Welcome`.
    pub(super) first: Option<First>,
}

impl Reader {
    pub(super) fn run(mut self) {
        self.first = Some(First {
            deadline: Instant::now() + lock(&self.guest).timing.first,
            dialed: false,
            reached: false,
            error: None,
        });
        while let Some(mut connection) = self.dial() {
            let Err(error) = self.read(&mut connection) else {
                self.inbox.send(Input::Links(Vec::new()));
                return;
            };
            drop(connection);
            lock(&self.outbox).take();
            self.inbox.send(Input::Links(Vec::new()));
            let _ = self.answers.send(Answer::Down);
            if self.leaving() {
                return;
            }
            attempt::link_dropped(Some(self.attempt.id()), &error);
            if let Some(first) = &mut self.first {
                first.failed(error);
            }
        }
    }

    /// The host's next message. Before its `Welcome`, a host that stays silent for
    /// [`HANDSHAKE_TIMEOUT`], or past the end of the join, counts as a dropped link.
    fn receive(&self, connection: &mut Connection<Message>) -> Result<Message, LinkError> {
        let Some(first) = &self.first else {
            return connection.receive();
        };
        connection
            .receive_timeout(first.left().min(HANDSHAKE_TIMEOUT))?
            .ok_or_else(|| LinkError::Io("The host did not welcome the guest.".into()))
    }

    /// Reads the host's messages until the link drops, or until the guest is no longer in the
    /// game (`Ok`): the host refused them, or the player cancelled the join.
    fn read(&mut self, connection: &mut Connection<Message>) -> Result<(), LinkError> {
        loop {
            match self.receive(connection)? {
                Message::Welcome { seat: _, room } | Message::Room(room) => {
                    if self.first.take().is_some() {
                        if !self.phase.advance(Stage::Joining, Stage::Joined) {
                            leave(connection);
                            return Ok(());
                        }
                        self.attempt.reached(Step::Welcome, None);
                        let route = connection.peer().route;
                        self.attempt.finish("welcomed", Some(route), None);
                        if let Some(local) = &self.local {
                            local.forget();
                        }
                    }
                    self.remember(&room);
                    self.show_link(connection, &room);
                    self.show(room);
                }
                Message::Update(mut update) => {
                    if let Some(table) = self.table {
                        vellum_module_client::bind_places(
                            &mut update.view,
                            std::slice::from_ref(table),
                        );
                    }
                    // Without the records, every card of the view draws as the card back.
                    self.cards.give(*update);
                }
                Message::Reply { n, reply } => {
                    let _ = self.answers.send(Answer::Reply(n, reply));
                }
                Message::Refused(refusal) => {
                    if !self.phase.advance(Stage::Joining, Stage::Over)
                        && !self.phase.advance(Stage::Joined, Stage::Over)
                    {
                        return Ok(());
                    }
                    self.refused();
                    let (outcome, failure) = match refusal {
                        Refusal::Mismatch { .. } => ("version mismatch", Failure::VersionMismatch),
                        Refusal::Full => ("room full", Failure::RoomFull),
                        Refusal::Started => ("game started", Failure::GameStarted),
                    };
                    let route = connection.peer().route;
                    self.attempt.finish(outcome, Some(route), None);
                    self.inbox.send(Input::Failure(failure));
                    return Ok(());
                }
                // What only a guest sends, or probe traffic, which a seated guest ignores.
                Message::Hello { .. }
                | Message::Probe { .. }
                | Message::Lobby(_)
                | Message::PickDeck { .. }
                | Message::PickSupplement { .. }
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
        if self.room.is_none() {
            let id = room
                .mode
                .as_ref()
                .map_or(room.format.as_str(), |mode| &mode.id);
            self.table = self.modes.table(id);
        }
        self.room = Some(room.clone());
        self.inbox.send(Input::Room(room));
    }

    /// Tells the client how the host of `room` is reached, now and after each round trip.
    fn show_link(&self, connection: &mut Connection<Message>, room: &RoomView) {
        let host = host_name(room);
        let inbox = self.inbox.clone();
        let show = move |peer: PeerInfo| {
            inbox.send(Input::Links(vec![peer_link(&host, &peer)]));
        };
        show(connection.peer());
        connection.watch_round_trip(show);
    }

    /// Keeps the invite, the host's name and whether the room's game is over in `last.json`.
    fn remember(&self, room: &RoomView) {
        let Some(data) = lock(&self.guest).data.clone() else {
            return;
        };
        let host = host_name(room);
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
                serde_json::json!({ "error": attempt::text(&error) }),
            );
        }
        if let Err(error) = Peers::record(&data, self.invite.key, &host, Some(self.invite.relay)) {
            vellum_session::journal::warn(
                "multiplayer",
                "the peer history could not be saved",
                serde_json::json!({ "error": attempt::text(&error) }),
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
                serde_json::json!({ "error": attempt::text(&error) }),
            );
        }
    }

    /// Dials until the host answers, and says hello. A new join dials at once and then every
    /// `retry` until its time has passed, when it fails. A guest whose link dropped is shown
    /// disconnected and dials every `retry` until the `window` has passed, when it shows the
    /// notice once and dials every `slow` with no end. `None` when the join failed or the
    /// session left.
    fn dial(&mut self) -> Option<Connection<Message>> {
        if let Some(mut room) = self.room.take() {
            if let Some(seat) = room.seats.get_mut(usize::from(room.you)) {
                seat.connected = false;
            }
            self.show(room);
        }
        let timing = lock(&self.guest).timing;
        let window = Instant::now() + timing.window;
        let mut noticed = false;
        loop {
            let wait = match &mut self.first {
                Some(first) if !first.dialed => {
                    first.dialed = true;
                    None
                }
                Some(_) => Some(timing.retry),
                None => {
                    if !noticed && Instant::now() >= window {
                        noticed = true;
                        self.inbox.send(Input::Failure(Failure::HostLost));
                    }
                    Some(if noticed { timing.slow } else { timing.retry })
                }
            };
            if let Some(wait) = wait {
                match self.hear(Some(wait)) {
                    Heard::Waited => {}
                    Heard::Stop => return None,
                    Heard::Late => return self.fail(),
                    Heard::Dialed(_) => continue,
                }
            }
            // The dial runs on its own thread, so a slow one never keeps this thread from
            // hearing the stop. A connection that arrives after the stop is dropped with
            // the channel, before the host is sent a `Hello`.
            let (guest, invite, done) = (Arc::clone(&self.guest), self.invite, self.stop.clone());
            let attempt = Arc::clone(&self.attempt);
            spawn_named("multiplayer-dial", move || {
                let _ = done.send(Event::Dialed(connect(&guest, &invite, &attempt)));
            });
            let dialed = match self.hear(None) {
                Heard::Dialed(dialed) => dialed,
                Heard::Late => return self.fail(),
                Heard::Stop | Heard::Waited => return None,
            };
            let greeted = dialed.and_then(|connection| {
                connection.outbox().send(&self.hello())?;
                self.attempt.reached(Step::Hello, None);
                Ok(connection)
            });
            match greeted {
                Ok(mut connection) => {
                    let id = self.attempt.id().to_owned();
                    connection.watch_route(move |route| attempt::route_changed(Some(&id), route));
                    *lock(&self.outbox) = Some(connection.outbox());
                    // The session sends the stop before it closes `outbox`, so a stop that
                    // missed this connection is heard here.
                    if self.leaving() {
                        leave(&connection);
                        return None;
                    }
                    return Some(connection);
                }
                Err(error) => {
                    if let Some(first) = &mut self.first {
                        first.failed(error);
                    }
                }
            }
        }
    }

    /// Waits for the session to leave or a dial to finish, for `wait` at most, or with no limit
    /// when it is `None`. A join in progress also stops waiting when its time has passed.
    fn hear(&self, wait: Option<Duration>) -> Heard {
        let left = self.first.as_ref().map(First::left);
        let event = match wait.into_iter().chain(left).min() {
            Some(limit) => self.stopped.recv_timeout(limit),
            None => (self.stopped.recv()).map_err(|_| RecvTimeoutError::Disconnected),
        };
        match event {
            Ok(Event::Dialed(dialed)) => Heard::Dialed(dialed),
            Ok(Event::Stop) | Err(RecvTimeoutError::Disconnected) => Heard::Stop,
            Err(RecvTimeoutError::Timeout) => match &self.first {
                Some(first) if first.left().is_zero() => Heard::Late,
                _ => Heard::Waited,
            },
        }
    }

    /// Ends a join whose time has passed, unless the player has just cancelled it.
    fn fail<T>(&mut self) -> Option<T> {
        let first = self.first.take()?;
        if self.phase.advance(Stage::Joining, Stage::Over) {
            let offline = !first.reached && first.error.is_some();
            let failure = if offline {
                JoinFailure::Offline
            } else {
                JoinFailure::NoAnswer
            };
            join_failed(&self.inbox, &self.attempt, failure, first.error.as_ref());
        }
        None
    }

    fn hello(&self) -> Message {
        let guest = lock(&self.guest);
        Message::Hello {
            wire: vellum_protocol::WIRE_HASH.to_owned(),
            version: guest.version.clone(),
            modules: guest
                .module_versions
                .iter()
                .map(|&(id, version)| (id.to_owned(), version.to_owned()))
                .collect(),
            name: guest.name.clone(),
            attempt: self.attempt.id().to_owned(),
            relay: guest.home_relay(),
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
