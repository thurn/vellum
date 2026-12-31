//! The host's room (`vellum_client::multiplayer::Hosting`, run by `Live`) against guests on
//! `MemoryLink`s: guests fill the open seats in order, the host adds and removes seats and
//! players rename themselves before the start, a full room, another version and a key
//! that holds no seat after the start are refused, a guest that drops reconnects by its key,
//! a guest's command acts only for its own seat, a bad frame closes only that guest's link,
//! links over the cap of those not yet past `Hello` are closed at once, and `room.json`
//! reopens a hosted game or lobby for its guest through the main menu's Continue.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use app_client::Input;
use app_client::command::{OpenRoom, Reply, SessionCommand, SessionError};
use app_screens::screens::start::Continuable;
use vellum_client::multiplayer::guest::PINGS;
use vellum_client::multiplayer::host::{PENDING_LINKS, Timing};
use vellum_client::multiplayer::{Endpoint, Last};
use vellum_client::session::{Live, Session};
use vellum_host::Inbox;
use vellum_link::{Connection, Invite, Link, LinkError, memory, wire};
use vellum_protocol::ipc::{ChooseRequest, SubmitSideboardRequest};
use vellum_protocol::match_play::{MatchPhase, MatchView, SideboardError, SideboardReply};
use vellum_protocol::multiplayer::{
    Message, Refusal, RoomState, RoomView, SeatCommand, SeatPlayer, SeatReply,
};
use vellum_protocol::protocol::{CandidateIndex, DecisionId, Status};
use vellum_protocol::{MatchLength, MatchOptions, SupplementLists};
use vellum_shell::{Dirs, Profile};

pub(super) const WAIT: Duration = Duration::from_secs(30);
/// How long a wait on one side lasts before the other side is looked at.
pub(super) const STEP: Duration = Duration::from_millis(20);
/// Long enough that no heartbeat is due while a test runs.
const PING: Duration = Duration::from_secs(600);
pub(super) const INVITE: Invite = Invite {
    relay: 0,
    key: [9; 32],
};
pub(super) const DECK: &str = "dimir-hogaak";

/// The host's app: its session, the inputs its client is sent, and the guests' way in.
pub(super) struct Host {
    pub(super) live: Live,
    pub(super) inputs: Receiver<Input>,
    pub(super) links: Sender<Box<dyn Link>>,
    /// The key files the endpoint was opened with.
    pub(super) keys: Arc<Mutex<Vec<PathBuf>>>,
}

pub(super) fn host(data: &Path, version: Option<&str>) -> Host {
    let (sender, inputs) = channel();
    let (links, accepted) = channel::<Box<dyn Link>>();
    let accepted = Arc::new(Mutex::new(accepted));
    let keys = Arc::new(Mutex::new(Vec::new()));
    let opened = Arc::clone(&keys);
    let open = move |key: &Path| -> Result<Endpoint, LinkError> {
        opened.lock().unwrap().push(key.to_owned());
        let closed = Arc::new(AtomicBool::new(false));
        let (waiting, shut) = (Arc::clone(&accepted), Arc::clone(&closed));
        let accept = move || -> Result<Box<dyn Link>, LinkError> {
            loop {
                if shut.load(Ordering::SeqCst) {
                    return Err(LinkError::Closed);
                }
                match waiting
                    .lock()
                    .unwrap()
                    .recv_timeout(Duration::from_millis(10))
                {
                    Ok(link) => return Ok(link),
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => return Err(LinkError::Closed),
                }
            }
        };
        Ok(Endpoint {
            invite: INVITE,
            accept: Box::new(accept),
            close: Box::new(move || closed.store(true, Ordering::SeqCst)),
            online: Box::new(|| true),
        })
    };
    let dirs = Dirs::new(data, data.join("logs"), &Profile::default());
    let timing = Timing {
        ping: PING,
        hello: WAIT,
        ..Timing::default()
    };
    let live = Live::new(Some(dirs), Inbox::new(sender, || true))
        .hosting_with(open)
        .hosting_timing(timing, version.map(str::to_owned));
    Host {
        live,
        inputs,
        links,
        keys,
    }
}

impl Host {
    pub(super) fn open(&mut self, seats: u8) {
        self.open_with_options(seats, MatchOptions::default());
    }

    pub(super) fn open_with_options(&mut self, seats: u8, options: MatchOptions) {
        let reply = self.live.run(SessionCommand::OpenRoom(OpenRoom {
            options,
            format: None,
            seats,
            deck: DECK.into(),
            name: "Ada".into(),
        }));
        assert_eq!(reply, Reply::Done(Ok(())));
        let room = self.room(|room| !room.invite.is_empty());
        assert_eq!(
            room.seats[0].player,
            SeatPlayer::Host { name: "Ada".into() }
        );
        assert_eq!(room.invite, INVITE.link());
    }

    /// Launches the app: what the main menu's Continue goes back to and whether the
    /// Multiplayer page offers Resume, read from the inputs up to the agents, which come last.
    fn launch(&mut self) -> (Option<Continuable>, bool) {
        self.live.begin();
        let (mut continuable, mut resumable) = (None, false);
        loop {
            match self.inputs.recv_timeout(WAIT).expect("the launch's inputs") {
                Input::SavedGame(offered) => continuable = Some(offered),
                Input::Multiplayer { resumable: r, .. } => resumable = r,
                Input::Agents(_) => return (continuable, resumable),
                _ => {}
            }
        }
    }

    /// A guest's link from the endpoint key `key`, before its `Hello`.
    fn link(&self, key: u8) -> (Connection<Message>, Box<dyn vellum_link::LinkSender>) {
        let (guest, host) = memory::pair();
        let raw = guest.try_clone_sender().unwrap();
        self.links
            .send(Box::new(host.with_peer_key([key; 32])))
            .unwrap();
        (Connection::new(guest, PINGS, PING).unwrap(), raw)
    }

    /// A guest from the key `key` that says hello as `name`.
    pub(super) fn dial(&self, key: u8, name: &str) -> Connection<Message> {
        let (connection, _) = self.link(key);
        hello(&connection, name, vellum_protocol::WIRE_HASH);
        connection
    }

    /// The next room the host's client is shown that `wanted` accepts.
    pub(super) fn room(&self, wanted: impl Fn(&RoomView) -> bool) -> RoomView {
        let deadline = Instant::now() + WAIT;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match self
                .inputs
                .recv_timeout(left)
                .expect("the host is shown the room")
            {
                Input::Room(room) if wanted(&room) => return room,
                _ => {}
            }
        }
    }

    /// The host's first open decision, the guest answering each of its own with its first
    /// candidate meanwhile: the seed is the clock's, so either seat may decide first.
    pub(super) fn deciding(&self, guest: &Connection<Message>) -> DecisionId {
        let deadline = Instant::now() + WAIT;
        let mut n = 1000;
        while Instant::now() < deadline {
            if let Ok(Input::Update(update)) = self.inputs.recv_timeout(STEP)
                && let Status::Deciding { decision } = update.view.status
            {
                return decision.id;
            }
            if let Ok(Some(Message::Update(update))) = guest.receive_timeout(STEP)
                && let Status::Deciding { decision } = update.view.status
            {
                n += 1;
                let command = SeatCommand::Choose(ChooseRequest {
                    decision: decision.id,
                    index: CandidateIndex(0),
                    continuation: None,
                });
                guest
                    .outbox()
                    .send(&Message::Command { n, command })
                    .unwrap();
            }
        }
        panic!("the host has no decision");
    }
}

pub(super) fn hello(connection: &Connection<Message>, name: &str, wire: &str) {
    connection
        .outbox()
        .send(&Message::Hello {
            wire: wire.into(),
            version: Some("guest-build".into()),
            modules: std::collections::BTreeMap::new(),
            name: name.into(),
            attempt: "0f3a9c12".into(),
            relay: None,
        })
        .unwrap();
}

/// The next message the guest receives.
pub(super) fn next(connection: &Connection<Message>) -> Message {
    connection
        .receive_timeout(WAIT)
        .expect("the link is open")
        .expect("the host sends a message")
}

/// The next message the guest receives that `wanted` accepts.
pub(super) fn until(
    connection: &Connection<Message>,
    wanted: impl Fn(&Message) -> bool,
) -> Message {
    loop {
        let message = next(connection);
        if wanted(&message) {
            return message;
        }
    }
}

pub(super) fn welcomed(connection: &Connection<Message>) -> (u8, RoomView) {
    match next(connection) {
        Message::Welcome { seat, room } => (seat, room),
        other => panic!("the guest was not welcomed: {other:?}"),
    }
}

/// Whether the host closed the guest's link.
fn closed(connection: &Connection<Message>) -> bool {
    let deadline = Instant::now() + WAIT;
    while Instant::now() < deadline {
        if connection.receive_timeout(WAIT).is_err() {
            return true;
        }
    }
    false
}

/// A room of two whose guest (key 1) is ready, and the game started.
pub(super) fn started(data: &Path) -> (Host, Connection<Message>) {
    start_pair(host(data, None), MatchOptions::default(), DECK)
}

pub(super) fn start_pair(
    mut host: Host,
    options: MatchOptions,
    deck: &str,
) -> (Host, Connection<Message>) {
    host.open_with_options(2, options);
    let guest = host.dial(1, "Bo");
    assert_eq!(welcomed(&guest).0, 1);
    for message in [
        Message::PickDeck { deck: deck.into() },
        Message::Ready(true),
    ] {
        guest.outbox().send(&message).unwrap();
    }
    until(
        &guest,
        |m| matches!(m, Message::Room(room) if room.seats[1].ready),
    );
    // The room is playing once the start is answered. The views that follow are left for
    // the test to read: the first may be either seat's first decision.
    assert_eq!(
        host.live.run(SessionCommand::StartRoom),
        Reply::Started(Ok(()))
    );
    (host, guest)
}

#[test]
fn guests_take_the_lowest_open_seats_until_the_room_is_full() {
    let data = tempfile::tempdir().unwrap();
    let mut host = host(data.path(), None);
    host.open(4);
    let agent = SessionCommand::SeatAgent {
        seat: 2,
        agent: true,
    };
    assert_eq!(host.live.run(agent), Reply::Done(Ok(())));
    let first = host.dial(1, "  Bo  ");
    let (seat, room) = welcomed(&first);
    assert_eq!((seat, room.you), (1, 1));
    assert_eq!(
        room.seats[1].player,
        SeatPlayer::Guest { name: "Bo".into() }
    );
    assert_eq!(room.seats[2].player, SeatPlayer::Agent);
    let second = host.dial(2, "Cy");
    assert_eq!(welcomed(&second).0, 3);
    let room = until(&first, |m| matches!(m, Message::Room(_)));
    let Message::Room(room) = room else {
        unreachable!()
    };
    assert_eq!(
        room.seats[3].player,
        SeatPlayer::Guest { name: "Cy".into() }
    );
    let third = host.dial(3, "Di");
    assert_eq!(next(&third), Message::Refused(Refusal::Full));
    assert!(closed(&third));
    // The host opens the AI's seat again, and a new guest takes it.
    let open = SessionCommand::SeatAgent {
        seat: 2,
        agent: false,
    };
    assert_eq!(host.live.run(open), Reply::Done(Ok(())));
    let fourth = host.dial(4, "Ed");
    assert_eq!(welcomed(&fourth).0, 2);
    // A removed guest's seat is gone, the guest after it moves up, and the removed guest's
    // key is refused from then on.
    assert_eq!(
        host.live.run(SessionCommand::RemoveSeat(2)),
        Reply::Done(Ok(()))
    );
    assert!(closed(&fourth));
    let room = host.room(|room| room.seats.len() == 3);
    assert_eq!(
        room.seats[2].player,
        SeatPlayer::Guest { name: "Cy".into() }
    );
    let again = host.dial(4, "Ed");
    assert_eq!(next(&again), Message::Refused(Refusal::Full));
    // A guest can't be ready before it picks a deck, nor pick a deck of another format.
    first.outbox().send(&Message::Ready(true)).unwrap();
    let Message::Room(room) = until(&first, |m| matches!(m, Message::Room(_))) else {
        unreachable!()
    };
    assert!(!room.seats[1].ready);
    let commander = Message::PickDeck {
        deck: "commander-urza".into(),
    };
    first.outbox().send(&commander).unwrap();
    let Message::Room(room) = until(&first, |m| matches!(m, Message::Room(_))) else {
        unreachable!()
    };
    assert_eq!(room.seats[1].deck, None);
    // A guest that is not ready holds the start back.
    assert_eq!(
        host.live.run(SessionCommand::StartRoom),
        Reply::Started(Err(SessionError::NotHost))
    );
    host.live.end();
}

#[test]
fn the_host_adds_and_removes_seats_and_players_rename_themselves() {
    let data = tempfile::tempdir().unwrap();
    let mut host = host(data.path(), None);
    host.open(2);
    let run = |host: &mut Host, command| host.live.run(command);
    let done = Reply::Done(Ok(()));
    // Add AI fills the open seat, and then adds a seat of its own. Add seat adds an open one.
    assert_eq!(
        run(&mut host, SessionCommand::AddSeat { agent: true }),
        done
    );
    assert_eq!(
        run(&mut host, SessionCommand::AddSeat { agent: true }),
        done
    );
    assert_eq!(
        run(&mut host, SessionCommand::AddSeat { agent: false }),
        done
    );
    let room = host.room(|room| room.seats.len() == 4);
    assert_eq!(room.seats[1].player, SeatPlayer::Agent);
    assert_eq!(room.seats[2].player, SeatPlayer::Agent);
    assert_eq!(room.seats[3].player, SeatPlayer::Open);
    let bo = host.dial(1, "Bo");
    assert_eq!(welcomed(&bo).0, 3);
    // Removing an AI's seat moves the seats after it up. A new open seat takes the next guest.
    assert_eq!(run(&mut host, SessionCommand::RemoveSeat(1)), done);
    assert_eq!(
        run(&mut host, SessionCommand::AddSeat { agent: false }),
        done
    );
    let cy = host.dial(2, "Cy");
    assert_eq!(welcomed(&cy).0, 3);
    // Removing Bo's seat closes Bo's link, and Cy, now in seat 2, keeps its link.
    assert_eq!(run(&mut host, SessionCommand::RemoveSeat(2)), done);
    assert!(closed(&bo));
    cy.outbox()
        .send(&Message::Rename {
            name: " Cyd ".into(),
        })
        .unwrap();
    let room = host.room(|room| {
        room.seats.len() == 3 && room.seats[2].player == SeatPlayer::Guest { name: "Cyd".into() }
    });
    assert_eq!(room.seats[1].player, SeatPlayer::Agent);
    // The host renames itself, and the guest sees it.
    assert_eq!(run(&mut host, SessionCommand::Rename("Ada L".into())), done);
    until(&cy, |m| {
        matches!(m, Message::Room(room)
            if room.you == 2 && room.seats[0].player == SeatPlayer::Host { name: "Ada L".into() })
    });
    // At the fewest seats, removing a player opens the seat, and an open seat stays.
    assert_eq!(run(&mut host, SessionCommand::RemoveSeat(1)), done);
    host.room(|room| room.seats.len() == 2);
    assert_eq!(run(&mut host, SessionCommand::RemoveSeat(1)), done);
    assert!(closed(&cy));
    let room = host.room(|room| room.seats.len() == 2 && room.seats[1].player == SeatPlayer::Open);
    assert_eq!(
        room.seats[0].player,
        SeatPlayer::Host {
            name: "Ada L".into()
        }
    );
    assert_eq!(
        run(&mut host, SessionCommand::RemoveSeat(1)),
        Reply::Done(Err(SessionError::NotHost))
    );
    assert_eq!(
        run(&mut host, SessionCommand::RemoveSeat(0)),
        Reply::Done(Err(SessionError::NotHost))
    );
    host.live.end();
}

#[test]
fn best_of_three_room_sends_the_same_options_to_the_host_and_guest_before_ready() {
    let data = tempfile::tempdir().unwrap();
    let options = MatchOptions {
        match_length: MatchLength::BestOfThree,
        ante: true,
    };
    let mut host = host(data.path(), None);
    host.open_with_options(2, options);

    let guest = host.dial(1, "Bo");
    let (_, welcome) = welcomed(&guest);
    let host_view = host.room(|room| matches!(room.seats[1].player, SeatPlayer::Guest { .. }));
    assert_eq!(host_view.options, options);
    assert_eq!(welcome.options, host_view.options);
    assert!(!welcome.seats[1].ready);
    assert!(!host_view.seats[1].ready);
    assert_eq!(
        host.live.run(SessionCommand::AddSeat { agent: false }),
        Reply::Done(Err(SessionError::NotHost))
    );
    let newcomer = host.dial(2, "Cy");
    assert_eq!(next(&newcomer), Message::Refused(Refusal::Full));

    drop(guest);
    host.live.end();
    let mut again = self::host(data.path(), None);
    assert_eq!(
        again.live.run(SessionCommand::ResumeRoom),
        Reply::Done(Ok(()))
    );
    let restored = again.room(|room| !room.invite.is_empty());
    assert_eq!(restored.options, options);
    let back = again.dial(1, "Bo");
    let (seat, restored_guest) = welcomed(&back);
    assert_eq!(seat, 1);
    assert_eq!(restored_guest.options, restored.options);
    assert!(!restored_guest.seats[1].ready);
    drop(back);
    again.live.end();
}

#[test]
fn best_of_three_wire_contract_refuses_incompatible_guests() {
    let data = tempfile::tempdir().unwrap();
    let mut host = host(data.path(), Some("host-build"));
    host.open(2);
    let (other_wire, _) = host.link(1);
    let other_definition = vellum_protocol::wire_hash(&["SubmitSideboardV2"]);
    hello(&other_wire, "Bo", &other_definition);
    let mismatch = Refusal::Mismatch {
        version: Some("host-build".into()),
    };
    assert_eq!(next(&other_wire), Message::Refused(mismatch.clone()));
    // The guest names `guest-build`, which is not the host's commit.
    let other_commit = host.dial(1, "Bo");
    assert_eq!(next(&other_commit), Message::Refused(mismatch));
    host.live.end();
}

#[test]
fn after_the_start_only_a_seated_key_connects_and_gets_its_seat_back() {
    let data = tempfile::tempdir().unwrap();
    let (mut host, guest) = started(data.path());
    let stranger = host.dial(2, "Cy");
    assert_eq!(next(&stranger), Message::Refused(Refusal::Started));
    drop(guest);
    host.room(|room| !room.seats[1].connected);
    let back = host.dial(1, "Bo");
    let (seat, room) = welcomed(&back);
    assert_eq!(seat, 1);
    assert!(matches!(room.state, RoomState::Playing { .. }));
    assert!(matches!(next(&back), Message::Update(_)));
    host.room(|room| room.seats[1].connected);
    host.live.end();
}

#[test]
fn a_guest_command_for_another_seats_decision_is_refused() {
    let data = tempfile::tempdir().unwrap();
    let (mut host, guest) = started(data.path());
    let decision = host.deciding(&guest);
    let choose = Message::Command {
        n: 5,
        command: SeatCommand::Choose(ChooseRequest {
            decision,
            index: CandidateIndex(0),
            continuation: None,
        }),
    };
    guest.outbox().send(&choose).unwrap();
    let reply = until(&guest, |m| matches!(m, Message::Reply { .. }));
    let Message::Reply {
        n: 5,
        reply: SeatReply::DecisionAction { result, .. },
    } = reply
    else {
        panic!("the guest's command is answered as a decision: {reply:?}");
    };
    assert!(
        matches!(result, Err(SessionError::NotYourDecision { seat: 1, .. })),
        "{result:?}"
    );
    host.live.end();
}

#[test]
fn a_bad_frame_closes_only_that_guests_link() {
    let data = tempfile::tempdir().unwrap();
    let mut host = host(data.path(), None);
    host.open(3);
    let (bad, mut raw) = host.link(1);
    hello(&bad, "Bo", vellum_protocol::WIRE_HASH);
    assert_eq!(welcomed(&bad).0, 1);
    let good = host.dial(2, "Cy");
    assert_eq!(welcomed(&good).0, 2);
    // Spaces compress to almost nothing but expand past the wire's 32 MiB of JSON.
    let huge = Message::PickDeck {
        deck: " ".repeat(wire::MAX_JSON_SIZE),
    };
    raw.send(&wire::encode(&huge)).unwrap();
    assert!(closed(&bad));
    let Message::Room(room) = until(
        &good,
        |m| matches!(m, Message::Room(room) if !room.seats[1].connected),
    ) else {
        unreachable!()
    };
    assert!(room.seats[2].connected);
    good.outbox()
        .send(&Message::PickDeck { deck: DECK.into() })
        .unwrap();
    until(
        &good,
        |m| matches!(m, Message::Room(room) if room.seats[2].deck.as_deref() == Some(DECK)),
    );
    // A message only a host sends closes the link too.
    let room = host.room(|_| true);
    good.outbox().send(&Message::Room(room)).unwrap();
    assert!(closed(&good));
    host.live.end();
}

#[test]
fn links_over_the_cap_of_those_waiting_to_say_hello_are_closed_at_once() {
    let data = tempfile::tempdir().unwrap();
    let mut host = host(data.path(), None);
    host.open(6);
    let waiting: Vec<_> = (1..=PENDING_LINKS)
        .map(|key| host.link(u8::try_from(key).unwrap()))
        .collect();
    let (over, _) = host.link(100);
    assert!(closed(&over));
    // The first link is still open: it says Hello after the link over the cap was closed, so
    // that link was closed for the cap, not after waiting out its own Hello time.
    let (first, _) = &waiting[0];
    hello(first, "Bo", vellum_protocol::WIRE_HASH);
    assert_eq!(welcomed(first).0, 1);
    // A Hello leaves a place under the cap for the next link.
    let next_guest = host.dial(101, "Cy");
    assert_eq!(welcomed(&next_guest).0, 2);
    host.live.end();
}

#[test]
fn room_json_reopens_a_hosted_game_for_its_guest() {
    let data = tempfile::tempdir().unwrap();
    let (mut host, guest) = started(data.path());
    host.deciding(&guest);
    drop(guest);
    host.live.end();
    let keys = host.keys.lock().unwrap().clone();
    assert_eq!(keys, [data.path().join("multiplayer").join("identity.key")]);
    assert!(Last::read(data.path()).is_none());

    // The player quit on purpose, so the launch only offers the hosted game.
    let dirs = Dirs::new(data.path(), data.path().join("logs"), &Profile::default());
    std::fs::write(dirs.quit_marker(), "").unwrap();
    let mut again = self::host(data.path(), None);
    let (continuable, resumable) = again.launch();
    assert!(resumable, "the hosted game is offered to resume");
    assert_eq!(continuable, Some(Continuable::Hosted));
    assert_eq!(
        again.live.run(SessionCommand::ResumeRoom),
        Reply::Done(Ok(()))
    );
    assert_eq!(*again.keys.lock().unwrap(), keys);
    let back = again.dial(1, "Bo");
    let (seat, room) = welcomed(&back);
    assert_eq!(seat, 1);
    assert!(matches!(room.state, RoomState::Playing { .. }));
    assert!(matches!(next(&back), Message::Update(_)));
    let stranger = again.dial(2, "Cy");
    assert_eq!(next(&stranger), Message::Refused(Refusal::Started));
    again.live.end();
}

/// `room.json` in `data` as JSON.
fn room_json(data: &Path) -> (PathBuf, serde_json::Value) {
    let path = data.join("multiplayer").join("room.json");
    let json = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    (path, json)
}

#[test]
fn continue_reopens_a_hosted_lobby_with_the_same_invite_until_the_room_is_over() {
    let data = tempfile::tempdir().unwrap();
    let mut host = host(data.path(), None);
    host.open(2);
    let guest = host.dial(1, "Bo");
    assert_eq!(welcomed(&guest).0, 1);
    drop(guest);
    host.live.end();
    let keys = host.keys.lock().unwrap().clone();
    // An app from before `updated` was kept wrote no time.
    let (path, mut json) = room_json(data.path());
    let object = json.as_object_mut().unwrap();
    assert!(
        object.remove("updated").is_some(),
        "room.json keeps its time"
    );
    std::fs::write(&path, json.to_string()).unwrap();

    let mut again = self::host(data.path(), None);
    assert_eq!(again.launch(), (Some(Continuable::Hosted), true));
    assert_eq!(
        again.live.run(SessionCommand::ResumeRoom),
        Reply::Done(Ok(()))
    );
    // The room is shown first without its invite, and again once the endpoint has opened.
    let room = again.room(|room| room.state == RoomState::Gathering && !room.invite.is_empty());
    assert_eq!(room.invite, INVITE.link());
    assert_eq!(
        room.seats[1].player,
        SeatPlayer::Guest { name: "Bo".into() }
    );
    assert_eq!(*again.keys.lock().unwrap(), keys);
    let back = again.dial(1, "Bo");
    assert_eq!(welcomed(&back).0, 1);
    drop(back);
    again.live.end();

    let (path, mut json) = room_json(data.path());
    json["over"] = true.into();
    std::fs::write(&path, json.to_string()).unwrap();
    let mut over = self::host(data.path(), None);
    assert_eq!(over.launch(), (None, false));
    over.live.end();
}

#[test]
fn a_single_player_game_saved_after_the_hosted_game_is_the_one_continued() {
    let data = tempfile::tempdir().unwrap();
    let (mut host, guest) = started(data.path());
    host.deciding(&guest);
    drop(guest);
    host.live.end();
    let dirs = Dirs::new(data.path(), data.path().join("logs"), &Profile::default());
    std::fs::write(dirs.quit_marker(), "").unwrap();
    // A single-player game started later, whose save is written after `room.json`: a copy of
    // the hosted game's save under a later start time.
    let (_, json) = room_json(data.path());
    let save = json["save"].as_str().expect("the room names its save");
    let replays = data.path().join("replays");
    // The bytes are read and written rather than copied with `fs::copy`, which on macOS clones
    // the file and keeps the source's older modification time, so the "later" save would read as
    // older than the room.
    std::thread::sleep(Duration::from_millis(20));
    let bytes = std::fs::read(replays.join(format!("{save}.json"))).unwrap();
    std::fs::write(replays.join("4000000000-1.json"), bytes).unwrap();
    let mut again = self::host(data.path(), None);
    assert_eq!(again.launch(), (Some(Continuable::Solo), true));
    again.live.end();
}

/// Opening the invite of the room this app hosts (an invite whose key is the room's, however
/// its relay reads) shows the host that room again and joins nothing: the host's app has no
/// way to dial, so a dial would answer `Disconnected`.
#[test]
fn joining_the_invite_of_the_room_it_hosts_shows_the_room() {
    let data = tempfile::tempdir().unwrap();
    let mut host = host(data.path(), None);
    host.open(2);
    for invite in [
        INVITE,
        Invite {
            relay: 3,
            key: INVITE.key,
        },
    ] {
        let reply = host.live.run(SessionCommand::Join {
            invite: invite.link(),
            name: "Ada".into(),
        });
        assert_eq!(reply, Reply::Done(Ok(())));
        let room = host.room(|_| true);
        assert_eq!(
            room.seats[0].player,
            SeatPlayer::Host { name: "Ada".into() }
        );
    }
}

#[test]
fn a_reopened_seat_is_taken_by_a_new_key_with_its_latest_view_and_the_old_key_is_refused() {
    let data = tempfile::tempdir().unwrap();
    let (mut host, guest) = started(data.path());
    drop(guest);
    host.room(|room| !room.seats[1].connected);
    assert_eq!(
        host.live.run(SessionCommand::ReopenSeat(1)),
        Reply::Done(Ok(()))
    );
    let other = host.dial(2, "Cy");
    let (seat, room) = welcomed(&other);
    assert_eq!(seat, 1);
    assert_eq!(
        room.seats[1].player,
        SeatPlayer::Guest { name: "Bo".into() }
    );
    // The seat's latest view arrives, and the new guest decides for its seat.
    let Message::Update(update) = until(&other, |m| matches!(m, Message::Update(_))) else {
        unreachable!();
    };
    if let Status::Deciding { decision } = update.view.status {
        let command = SeatCommand::Choose(ChooseRequest {
            decision: decision.id,
            index: CandidateIndex(0),
            continuation: None,
        });
        other
            .outbox()
            .send(&Message::Command { n: 1, command })
            .unwrap();
        let Message::Reply { reply, .. } = until(&other, |m| matches!(m, Message::Reply { .. }))
        else {
            unreachable!();
        };
        assert_eq!(
            reply,
            SeatReply::DecisionAction {
                decision: decision.id,
                result: Ok(())
            }
        );
    }
    host.room(|room| room.seats[1].connected);
    // The old key no longer holds the seat.
    let old = host.dial(1, "Bo");
    assert!(matches!(next(&old), Message::Refused(_)));
    let again = host.dial(2, "Cy");
    assert_eq!(welcomed(&again).0, 1);
    host.live.end();
}

#[test]
fn only_a_disconnected_guests_seat_can_be_reopened() {
    let data = tempfile::tempdir().unwrap();
    let (mut host, guest) = started(data.path());
    host.room(|room| room.seats[1].connected);
    let refused = Reply::Done(Err(SessionError::NotHost));
    assert_eq!(host.live.run(SessionCommand::ReopenSeat(1)), refused);
    assert_eq!(host.live.run(SessionCommand::ReopenSeat(0)), refused);
    assert_eq!(host.live.run(SessionCommand::ReopenSeat(5)), refused);
    drop(guest);
    host.live.end();
}

pub(super) fn guest_match(
    guest: &Connection<Message>,
    phase: MatchPhase,
) -> (vellum_protocol::SessionId, MatchView) {
    loop {
        match next(guest) {
            Message::Update(update) => {
                let view = update.view.match_view.unwrap();
                if view.phase == phase {
                    return (update.session, view);
                }
            }
            Message::Room(room) => assert_ne!(room.state, RoomState::Over),
            _ => {}
        }
    }
}

pub(super) fn host_break(host: &Host) -> MatchView {
    loop {
        match host.inputs.recv_timeout(WAIT).unwrap() {
            Input::Update(update) => {
                let view = update.view.match_view.unwrap();
                if view.phase == MatchPhase::Sideboarding {
                    return view;
                }
            }
            Input::Room(room) => assert_ne!(room.state, RoomState::Over),
            _ => {}
        }
    }
}

pub(super) fn submission(view: &MatchView) -> SubmitSideboardRequest {
    SubmitSideboardRequest {
        match_id: view.match_id,
        completed_game: view.game_number,
        main: view.sideboard.as_ref().unwrap().opening.main.clone(),
        basic_additions: vec![],
    }
}

pub(super) fn send_split(guest: &Connection<Message>, n: u64, request: &SubmitSideboardRequest) {
    guest
        .outbox()
        .send(&Message::Command {
            n,
            command: SeatCommand::SubmitSideboard(request.clone()),
        })
        .unwrap();
}

pub(super) fn split_reply(guest: &Connection<Message>, number: u64) -> SideboardReply {
    let Message::Reply {
        reply: SeatReply::Sideboard(reply),
        ..
    } = until(
        guest,
        |m| matches!(m, Message::Reply { n, .. } if *n == number),
    )
    else {
        panic!("expected a sideboard reply")
    };
    reply
}

#[test]
fn best_of_three_network_keeps_private_splits_and_links_until_the_clincher() {
    let data = tempfile::tempdir().unwrap();
    let mut host = host(data.path(), None);
    host.live = host.live.room_seed(17);
    let options = MatchOptions {
        match_length: MatchLength::BestOfThree,
        ante: false,
    };
    let (mut host, guest) = start_pair(host, options, "legacy-doomsday");
    let (first, playing) = guest_match(&guest, MatchPhase::Playing);
    assert_eq!(
        host.live.run(SessionCommand::Concede(first)),
        Reply::Done(Ok(()))
    );
    let (_, away) = guest_match(&guest, MatchPhase::Sideboarding);
    let home = host_break(&host);
    let local = submission(&home);
    let remote = submission(&away);
    assert_ne!(local.main, remote.main);
    assert_eq!(away.wins.you, 1);
    assert_eq!(home.wins.opponent, 1);
    assert_eq!(
        host.live.run(SessionCommand::PlayAgain),
        Reply::Done(Err(SessionError::NotHost))
    );

    send_split(&guest, 1, &local);
    assert!(split_reply(&guest, 1).is_err());
    send_split(&guest, 2, &remote);
    let (_, locked) = guest_match(&guest, MatchPhase::Sideboarding);
    let accepted = split_reply(&guest, 2).unwrap();
    assert_eq!(
        locked.sideboard.unwrap().locked,
        Some(accepted.locked.clone())
    );
    let waiting = host_break(&host);
    assert!(waiting.readiness.opponent && !waiting.readiness.you);
    assert_eq!(waiting.sideboard, home.sideboard);
    send_split(&guest, 3, &remote);
    assert_eq!(split_reply(&guest, 3), Ok(accepted));
    let mut conflict = remote.clone();
    // Moving one more card into the main deck is legal until the split locks.
    conflict
        .main
        .push((1, away.sideboard.unwrap().opening.sideboard[0].1.clone()));
    send_split(&guest, 4, &conflict);
    assert_eq!(
        split_reply(&guest, 4),
        Err(SideboardError::AlreadySubmitted)
    );
    assert!(matches!(
        host.live.run(SessionCommand::SubmitSideboard(local)),
        Reply::Sideboard(Ok(_))
    ));
    let (second, next_game) = guest_match(&guest, MatchPhase::Playing);
    assert_ne!(first, second);
    assert_eq!(next_game.game_number, 2);
    assert_eq!(next_game.match_id, playing.match_id);
    host.room(|room| room.state == RoomState::Playing { session: second });
    send_split(&guest, 5, &remote);
    assert_eq!(split_reply(&guest, 5), Err(SideboardError::StaleGame));
    assert_eq!(
        host.live.run(SessionCommand::Concede(second)),
        Reply::Done(Ok(()))
    );
    host.room(|room| room.state == RoomState::Over);
    until(
        &guest,
        |m| matches!(m, Message::Room(room) if room.state == RoomState::Over),
    );
    let (_, finished) = guest_match(&guest, MatchPhase::Finished);
    assert_eq!(finished.wins.you, 2);
    assert!(finished.sideboard.is_none());
    assert_eq!(
        host.live.run(SessionCommand::PlayAgain),
        Reply::Done(Ok(()))
    );
    host.live.end();
}

#[test]
fn best_of_three_network_rejoin_guest_finishes_the_break_after_host_resume() {
    let data = tempfile::tempdir().unwrap();
    let mut original = host(data.path(), None);
    original.live = original.live.room_seed(29);
    let options = MatchOptions {
        match_length: MatchLength::BestOfThree,
        ante: false,
    };
    let (mut original, guest) = start_pair(original, options, "legacy-doomsday");
    let (first, _) = guest_match(&guest, MatchPhase::Playing);
    assert_eq!(
        original.live.run(SessionCommand::Concede(first)),
        Reply::Done(Ok(()))
    );
    let (_, opening) = guest_match(&guest, MatchPhase::Sideboarding);
    let local = submission(&host_break(&original));
    let mut invalid = local.clone();
    invalid.main.clear();
    assert!(matches!(
        original.live.run(SessionCommand::SubmitSideboard(invalid)),
        Reply::Sideboard(Err(_))
    ));
    assert!(matches!(
        original.live.run(SessionCommand::SubmitSideboard(local)),
        Reply::Sideboard(Ok(_))
    ));
    let (_, waiting) = guest_match(&guest, MatchPhase::Sideboarding);
    assert_eq!(waiting.sideboard, opening.sideboard);
    assert!(waiting.readiness.opponent && !waiting.readiness.you);
    drop(guest);
    original.live.end();

    let mut restored = host(data.path(), None);
    assert_eq!(
        restored.live.run(SessionCommand::ResumeRoom),
        Reply::Done(Ok(()))
    );
    let back = restored.dial(1, "Bo");
    assert_eq!(welcomed(&back).0, 1);
    let (_, resumed) = guest_match(&back, MatchPhase::Sideboarding);
    assert_eq!(resumed.readiness, waiting.readiness);
    assert_eq!(resumed.sideboard, opening.sideboard);
    let locked = host_break(&restored);
    assert!(locked.sideboard.unwrap().locked.is_some());
    let request = submission(&resumed);
    send_split(&back, 1, &request);
    // The new worker can publish its first view before the command reply.
    assert!(split_reply(&back, 1).is_ok());
    let room = restored
        .room(|room| matches!(room.state, RoomState::Playing { session } if session != first));
    let RoomState::Playing { session } = room.state else {
        unreachable!()
    };
    send_split(&back, 2, &request);
    assert_eq!(split_reply(&back, 2), Err(SideboardError::StaleGame));
    let rejoined = restored.dial(1, "Bo");
    assert_eq!(welcomed(&rejoined).1.state, room.state);
    let (current, playing) = guest_match(&rejoined, MatchPhase::Playing);
    assert_eq!(current, session);
    assert_eq!(playing.game_number, 2);
    assert_eq!(playing.match_id, opening.match_id);
    restored.live.end();
}

/// The sheets that a view shows for each player, its own first.
fn sheets(update: &vellum_protocol::GameUpdate) -> Vec<Vec<u8>> {
    (update.view.players.seats.iter())
        .map(|player| player.sticker_sheets.clone())
        .collect()
}

/// The sheets the guest is first shown, each player answering with their first candidate until
/// then: whoever won the flip says who plays first before any sheet is chosen.
fn first_sheets(host: &mut Host, guest: &Connection<Message>) -> Vec<Vec<u8>> {
    let choose = |decision| ChooseRequest {
        decision,
        index: CandidateIndex(0),
        continuation: None,
    };
    let deadline = Instant::now() + WAIT;
    let mut n = 0;
    while Instant::now() < deadline {
        if let Ok(Input::Update(update)) = host.inputs.recv_timeout(STEP)
            && let Status::Deciding { decision } = update.view.status
        {
            host.live.run(SessionCommand::Choose(choose(decision.id)));
        }
        if let Ok(Some(Message::Update(update))) = guest.receive_timeout(STEP) {
            let shown = sheets(&update);
            if shown.iter().any(|sheets| !sheets.is_empty()) {
                return shown;
            }
            if let Status::Deciding { decision } = update.view.status {
                n += 1;
                let command = SeatCommand::Choose(choose(decision.id));
                (guest.outbox())
                    .send(&Message::Command { n, command })
                    .unwrap();
            }
        }
    }
    panic!("the guest is shown no sheets");
}

#[test]
fn a_hosted_game_keeps_a_guests_sheets_through_a_reconnection() {
    let data = tempfile::tempdir().unwrap();
    let mut host = host(data.path(), None);
    host.open(2);
    let guest = host.dial(1, "Bo");
    welcomed(&guest);
    let ten = SupplementLists {
        attractions: Vec::new(),
        sticker_sheets: (1..=10).map(|n| (1, format!("sunf:{n}"))).collect(),
    };
    let send = |message| guest.outbox().send(&message).unwrap();
    send(Message::PickDeck { deck: DECK.into() });
    send(Message::PickSupplement {
        supplement: Some(ten.clone()),
    });
    send(Message::Ready(true));
    until(&guest, |m| {
        matches!(m, Message::Room(room)
            if room.seats[1].ready && room.supplement.as_ref() == Some(&ten))
    });
    let seen = host.room(|room| room.seats[1].ready);
    assert_eq!(seen.seats[1].sticker_sheets, 10);
    assert_eq!(seen.supplement, None);
    assert_eq!(
        host.live.run(SessionCommand::StartRoom),
        Reply::Started(Ok(()))
    );
    let first = first_sheets(&mut host, &guest);
    assert!(first[1].is_empty(), "the host brought none");
    assert_eq!(first[0].len(), 3);
    assert!(first[0].iter().all(|sheet| (1..=10).contains(sheet)));

    drop(guest);
    let back = host.dial(1, "Bo");
    welcomed(&back);
    let Message::Update(update) = until(&back, |m| matches!(m, Message::Update(_))) else {
        unreachable!()
    };
    assert_eq!(sheets(&update), first);
    host.live.end();
}
