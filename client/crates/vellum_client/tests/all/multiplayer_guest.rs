//! The guest's session (`vellum_client::multiplayer::Remote`) against a fake host on a
//! `MemoryLink`: what the host sends reaches the client's inbox, the guest's commands reach the
//! host, a dropped link is dialed again within its window, and a refusal becomes a notice.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use app_client::command::{Reply, SessionCommand, SessionError};
use app_client::driver::Recording;
use app_client::{Failure, Input, JoinState};
use game_art::faces::FaceList;
use game_probe::story::{Body, Story};
use vellum_client::multiplayer::guest::PINGS;
use vellum_client::multiplayer::{Attempt, Guest, Last, Remote, Timing};
use vellum_client::session::Session;
use vellum_host::Inbox;
use vellum_link::{Connection, Invite, Link, LinkError, memory};
use vellum_protocol::ipc::{CancelProposalRequest, ChooseRequest, RespondRequest};
use vellum_protocol::multiplayer::{
    Message, Refusal, RoomState, RoomView, SeatCommand, SeatPlayer, SeatReply, SeatView,
};
use vellum_protocol::protocol::{
    CandidateIndex, DecisionId, SessionId, ShortcutResponse, Side, ZoneName,
};
use vellum_protocol::testing::ViewBuilder;
use vellum_protocol::{GameUpdate, StartRequest};

const WAIT: Duration = Duration::from_secs(10);

const INVITE: Invite = Invite {
    relay: 0,
    key: [7; 32],
};

/// The host's ends of the links the guest dials, and whether a dial reaches the host.
struct FakeHost {
    links: Receiver<Connection<Message>>,
    reachable: Arc<AtomicBool>,
    dials: Arc<AtomicUsize>,
}

impl FakeHost {
    /// The next link the guest opens, after its `Hello`.
    fn accept(&self) -> Connection<Message> {
        let mut connection = self.links.recv_timeout(WAIT).expect("the guest dials");
        match connection.receive().expect("the guest says hello") {
            Message::Hello { wire, name, .. } => {
                assert_eq!(wire, vellum_protocol::WIRE_HASH);
                assert_eq!(name, "Bo");
            }
            other => panic!("the guest's first message is {other:?}"),
        }
        connection
    }
}

/// A guest whose inputs come out of the receiver, dialing the fake host, with its data folder.
fn guest(window: Duration) -> (Remote, Receiver<Input>, FakeHost, tempfile::TempDir) {
    let data = tempfile::tempdir().expect("a data folder");
    let (sender, inputs) = channel();
    let (hosts, links) = channel();
    let hosts = Mutex::new(hosts);
    let reachable = Arc::new(AtomicBool::new(true));
    let dials = Arc::new(AtomicUsize::new(0));
    let (up, count) = (Arc::clone(&reachable), Arc::clone(&dials));
    let dial = move |invite: &Invite, _: &Attempt| -> Result<Box<dyn Link>, LinkError> {
        assert_eq!(*invite, INVITE);
        count.fetch_add(1, Ordering::SeqCst);
        if !up.load(Ordering::SeqCst) {
            return Err(LinkError::Io("unreachable".into()));
        }
        let (guest_end, host_end) = memory::pair();
        let host = Connection::new(host_end, PINGS, WAIT * 6).expect("the host's end runs");
        hosts
            .lock()
            .unwrap()
            .send(host)
            .map_err(|_| LinkError::Closed)?;
        Ok(Box::new(guest_end))
    };
    let mut guest = Guest::new("Bo".into(), Some(data.path().to_owned()), Box::new(dial));
    guest.timing = Timing {
        first: WAIT,
        retry: Duration::from_millis(10),
        window,
        slow: Duration::from_millis(20),
        ping: WAIT * 6,
        reply: WAIT,
    };
    let remote = Remote::new(guest, Inbox::new(sender, || true));
    let host = FakeHost {
        links,
        reachable,
        dials,
    };
    (remote, inputs, host, data)
}

pub(super) fn room(guest_connected: bool) -> RoomView {
    let seat = |player, connected| SeatView {
        player,
        deck: None,
        ready: false,
        connected,
        attractions: 0,
        sticker_sheets: 0,
    };
    RoomView {
        mode: None,
        options: vellum_protocol::MatchOptions::default(),
        format: "constructed".into(),
        invite: INVITE.link(),
        seats: vec![
            seat(SeatPlayer::Host { name: "Ada".into() }, true),
            seat(SeatPlayer::Guest { name: "Bo".into() }, guest_connected),
        ],
        you: 1,
        state: RoomState::Gathering,
        supplement: None,
    }
}

fn next(inputs: &Receiver<Input>) -> Input {
    loop {
        let input = inputs
            .recv_timeout(WAIT)
            .expect("an input reaches the inbox");
        // Sent beside the room, and tested in `host_relay.rs`.
        if !matches!(input, Input::Links(_)) {
            return input;
        }
    }
}

/// Joins from the invite's link and welcomes the guest to seat 1.
fn joined(remote: &mut Remote, inputs: &Receiver<Input>, host: &FakeHost) -> Connection<Message> {
    let reply = remote.run(SessionCommand::Join {
        invite: format!(" {} ", INVITE.link()),
        name: String::new(),
    });
    assert_eq!(reply, Reply::Done(Ok(())));
    assert_eq!(next(inputs), Input::Joining(JoinState::Connecting));
    let connection = host.accept();
    let welcome = Message::Welcome {
        seat: 1,
        room: room(true),
    };
    connection.outbox().send(&welcome).unwrap();
    assert_eq!(next(inputs), Input::Room(room(true)));
    connection
}

#[test]
fn a_welcome_and_updates_reach_the_inbox_and_the_invite_is_kept() {
    let (mut remote, inputs, host, data) = guest(WAIT);
    let connection = joined(&mut remote, &inputs, &host);
    let last = Last::read(data.path()).expect("last.json is written on Welcome");
    assert_eq!(
        (last.invite.as_str(), last.host.as_str(), last.over),
        (INVITE.code().as_str(), "Ada", false)
    );
    assert!(
        !last.updated.is_empty(),
        "last.json keeps when it was written"
    );
    let update = GameUpdate {
        session: SessionId(3),
        view: ViewBuilder::sample().build(),
    };
    let mut ready = room(true);
    ready.seats[1].ready = true;
    let outbox = connection.outbox();
    outbox
        .send(&Message::Update(Box::new(update.clone())))
        .unwrap();
    outbox.send(&Message::Room(ready.clone())).unwrap();
    let Input::Cards(records) = next(&inputs) else {
        panic!("the records of the view's cards come before the view");
    };
    for object in &update.view.objects {
        if let Some(name) = &object.name {
            assert!(records.cards.contains_key(name), "{name} has no record");
        }
    }
    assert_eq!(next(&inputs), Input::Update(Box::new(update)));
    assert_eq!(next(&inputs), Input::Room(ready));
    remote.end();
}

/// A card that first appears after the opening view (a token a spell made, a card revealed from
/// the opponent's hand) is given its record before the view that shows it.
#[test]
fn a_name_first_shown_after_the_opening_view_is_given_before_that_view() {
    let (mut remote, inputs, host, _data) = guest(WAIT);
    let connection = joined(&mut remote, &inputs, &host);
    let outbox = connection.outbox();
    let mut builder = ViewBuilder::sample();
    let opening = GameUpdate {
        session: SessionId(3),
        view: builder.build(),
    };
    outbox
        .send(&Message::Update(Box::new(opening.clone())))
        .unwrap();
    assert!(matches!(next(&inputs), Input::Cards(_)));
    assert_eq!(next(&inputs), Input::Update(Box::new(opening)));
    builder.card(ZoneName::Hand, Side::YOU, "Force of Will");
    builder.card(ZoneName::Battlefield, Side::YOU, "Goblin");
    let later = GameUpdate {
        session: SessionId(3),
        view: builder.build(),
    };
    outbox
        .send(&Message::Update(Box::new(later.clone())))
        .unwrap();
    let Input::MoreCards(records) = next(&inputs) else {
        panic!("new names are appended without replacing the face list");
    };
    assert!(records.cards.contains_key("Force of Will"));
    assert_eq!(next(&inputs), Input::Update(Box::new(later)));
    remote.end();
}

/// Repeating the guest opening hand: once the opening cards have uploaded layers, drawing a new
/// card sends `Input::MoreCards`, keeps the client's face generation and every existing card's
/// layer intact, and leaves the opponent's hand hidden.
#[test]
fn guest_opening_hand_keeps_uploaded_faces_when_later_card_is_drawn() {
    let (mut remote, inputs, host, _data) = guest(WAIT);
    let connection = joined(&mut remote, &inputs, &host);
    let outbox = connection.outbox();

    let mut builder = ViewBuilder::new();
    let opening_hand = [
        "Force of Will",
        "Swords to Plowshares",
        "Ponder",
        "Thundertrap Trainer",
        "Island",
        "Prismatic Vista",
    ];
    for name in opening_hand {
        builder.card(ZoneName::Hand, Side::YOU, name);
    }
    for _ in 0..7 {
        builder.card(ZoneName::Hand, Side::OPPONENT, "");
    }
    let opening = GameUpdate {
        session: SessionId(3),
        view: builder.build(),
    };
    outbox
        .send(&Message::Update(Box::new(opening.clone())))
        .unwrap();

    let mut client = app_client::Client::new(crate::test_data::data(), app_client::Config::LARGEST);
    let first = next(&inputs);
    assert!(matches!(first, Input::Cards(_)));
    client.handle(first);
    let opening_update = next(&inputs);
    assert_eq!(opening_update, Input::Update(Box::new(opening)));
    client.handle(opening_update);
    for ready in client.faces().all_ready().collect::<Vec<_>>() {
        client.handle(Input::Device(kit_ui::input::Input::Assets(ready)));
    }
    let generation = client.face_generation();
    let expected: Vec<(&str, u16)> = opening_hand
        .iter()
        .map(|&name| {
            let layer = client
                .face_layers()
                .board_layer(name)
                .expect("opening card has a board layer");
            (name, layer)
        })
        .collect();

    builder.card(ZoneName::Hand, Side::YOU, "Scalding Tarn");
    let later = GameUpdate {
        session: SessionId(3),
        view: builder.build(),
    };
    outbox
        .send(&Message::Update(Box::new(later.clone())))
        .unwrap();

    let more = next(&inputs);
    assert!(
        matches!(more, Input::MoreCards(_)),
        "a new card drawn mid-game must extend rather than replace the face list"
    );
    client.handle(more);
    let later_update = next(&inputs);
    assert_eq!(later_update, Input::Update(Box::new(later)));
    client.handle(later_update);

    assert_eq!(client.face_generation(), generation);
    for (name, layer) in expected {
        assert_eq!(
            client.face_layers().board_layer(name),
            Some(layer),
            "{name} must keep its uploaded board layer"
        );
    }
    assert!(client.faces().find("Scalding Tarn").is_some());
    assert!(client.take_faceless().is_empty());
    remote.end();
}

/// Fixture replay supplies records for every string in a view. Send the two captured
/// updates over the link so the guest has to supply the trigger's record itself.
#[test]
fn a_guest_gets_the_record_of_a_trigger_without_a_source_object() {
    let source = include_str!("../../../game_table/stories/monarch-trigger.story");
    let Body::Capture { capture, .. } = Story::parse(source).unwrap().body else {
        panic!("expected the captured combat damage trigger");
    };
    let mut updates = Recording(capture.messages).views().unwrap();
    let update = updates.pop().unwrap();
    let before = updates.pop().unwrap();
    // A guest can join with the trigger already on the stack, or see it go on
    // the stack and resolve within a single script. Exercise each path alone.
    let mut on_stack = update.clone();
    on_stack.view.script = None;
    let mut in_script = update;
    in_script.view.stack.clear();
    for trigger in [on_stack, in_script] {
        let (mut remote, inputs, host, _data) = guest(WAIT);
        let connection = joined(&mut remote, &inputs, &host);
        let outbox = connection.outbox();
        outbox
            .send(&Message::Update(Box::new(before.clone())))
            .unwrap();
        let Input::Cards(opening) = next(&inputs) else {
            panic!("expected the cards on the table before the trigger");
        };
        let mut faces = FaceList::from_records(&opening);
        assert!(faces.find("The Monarch").is_none());
        assert!(matches!(next(&inputs), Input::Update(_)));

        outbox
            .send(&Message::Update(Box::new(trigger.clone())))
            .unwrap();
        let Input::MoreCards(records) = next(&inputs) else {
            panic!("the trigger's record must arrive before its view");
        };
        faces.extend_records(&records);
        assert!(faces.plate("The Monarch", None, true, 1).is_some());
        assert_eq!(next(&inputs), Input::Update(Box::new(trigger)));
        remote.end();
    }
}

#[test]
fn commands_go_to_the_host_and_its_replies_come_back() {
    let (mut remote, inputs, host, _data) = guest(WAIT);
    let mut connection = joined(&mut remote, &inputs, &host);
    let decision = DecisionId {
        session: SessionId(3),
        seq: 4,
    };
    let choose = ChooseRequest {
        decision,
        index: CandidateIndex(2),
        continuation: None,
    };
    let answering = std::thread::spawn(move || {
        let Message::Command { n, command } = connection.receive().unwrap() else {
            panic!("the guest sends a command");
        };
        assert_eq!(command, SeatCommand::Choose(choose));
        let reply = SeatReply::DecisionAction {
            decision,
            result: Err(SessionError::NotDeciding),
        };
        connection
            .outbox()
            .send(&Message::Reply { n, reply })
            .unwrap();
        connection
    });
    assert_eq!(
        remote.run(SessionCommand::Choose(choose)),
        Reply::DecisionAction {
            decision,
            result: Err(SessionError::NotDeciding)
        }
    );
    let _connection = answering.join().unwrap();
    let start = StartRequest {
        mode: None,
        match_length: vellum_protocol::MatchLength::One,
        agent: "champion".into(),
        seed: None,
        fair: false,
        deck: vellum_protocol::RANDOM_DECK.into(),
        opponent_deck: None,
        work: None,
        format: None,
        opponents: None,
        ante: false,
        supplements: Vec::new(),
    };
    assert_eq!(
        remote.run(SessionCommand::Start(start)),
        Reply::Started(Err(SessionError::NotHost)),
        "only the host's app starts a game"
    );
    remote.end();
}

/// A guest asked to answer a shortcut proposal sends its answer as `Respond`, and a withdrawal
/// as `CancelProposal`, and the host's reply to each comes back.
#[test]
fn a_shortcut_answer_and_withdrawal_go_to_the_host() {
    let (mut remote, inputs, host, _data) = guest(WAIT);
    let mut connection = joined(&mut remote, &inputs, &host);
    let respond = RespondRequest {
        proposal: 2,
        response: ShortcutResponse::RespondAt(3),
    };
    let cancel = CancelProposalRequest { proposal: 2 };
    let answering = std::thread::spawn(move || {
        for (expected, result) in [
            (SeatCommand::Respond(respond), Ok(())),
            (
                SeatCommand::CancelProposal(cancel),
                Err(SessionError::NoProposal { proposal: 2 }),
            ),
        ] {
            let Message::Command { n, command } = connection.receive().unwrap() else {
                panic!("the guest sends a command");
            };
            assert_eq!(command, expected);
            let reply = SeatReply::Done(result);
            connection
                .outbox()
                .send(&Message::Reply { n, reply })
                .unwrap();
        }
        connection
    });
    assert_eq!(
        remote.run(SessionCommand::RespondShortcut(respond)),
        Reply::Done(Ok(()))
    );
    assert_eq!(
        remote.run(SessionCommand::CancelProposal(cancel)),
        Reply::Done(Err(SessionError::NoProposal { proposal: 2 }))
    );
    let _connection = answering.join().unwrap();
    remote.end();
}

#[test]
fn a_dropped_link_is_dialed_again_and_shows_the_guest_disconnected() {
    let (mut remote, inputs, host, _data) = guest(WAIT);
    let connection = joined(&mut remote, &inputs, &host);
    host.reachable.store(false, Ordering::SeqCst);
    drop(connection);
    assert_eq!(next(&inputs), Input::Room(room(false)));
    while host.dials.load(Ordering::SeqCst) < 3 {
        std::thread::sleep(Duration::from_millis(5));
    }
    host.reachable.store(true, Ordering::SeqCst);
    let connection = host.accept();
    let welcome = Message::Welcome {
        seat: 1,
        room: room(true),
    };
    connection.outbox().send(&welcome).unwrap();
    assert_eq!(next(&inputs), Input::Room(room(true)));
    assert!(remote.is_joined());
    remote.end();
}

#[test]
fn a_host_out_of_reach_past_the_window_raises_one_notice_and_dialing_goes_on() {
    let (mut remote, inputs, host, _data) = guest(Duration::from_millis(100));
    let connection = joined(&mut remote, &inputs, &host);
    host.reachable.store(false, Ordering::SeqCst);
    drop(connection);
    assert_eq!(next(&inputs), Input::Room(room(false)));
    assert_eq!(next(&inputs), Input::Failure(Failure::HostLost));
    // The guest is still in the game and keeps dialing, now at the slow interval.
    let after = host.dials.load(Ordering::SeqCst);
    while host.dials.load(Ordering::SeqCst) < after + 3 {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(remote.is_joined());
    // The host returns: the guest reconnects and the notice is not shown a second time.
    host.reachable.store(true, Ordering::SeqCst);
    let connection = host.accept();
    let welcome = Message::Welcome {
        seat: 1,
        room: room(true),
    };
    connection.outbox().send(&welcome).unwrap();
    assert_eq!(next(&inputs), Input::Room(room(true)));
    assert!(remote.is_joined());
    // Leaving stops the dialing.
    remote.end();
    host.reachable.store(false, Ordering::SeqCst);
    drop(connection);
    std::thread::sleep(Duration::from_millis(100));
    let settled = host.dials.load(Ordering::SeqCst);
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(host.dials.load(Ordering::SeqCst), settled);
}

#[test]
fn a_refusal_becomes_a_notice_and_is_not_dialed_again() {
    let (mut remote, inputs, host, data) = guest(WAIT);
    // The refusing host's game is the one last joined, which Continue offered until now.
    let last = serde_json::json!({ "invite": INVITE.code(), "host": "Ada" });
    std::fs::create_dir_all(data.path().join("multiplayer")).unwrap();
    std::fs::write(Last::path(data.path()), last.to_string()).unwrap();
    let reply = remote.run(SessionCommand::Join {
        invite: INVITE.code(),
        name: String::new(),
    });
    assert_eq!(reply, Reply::Done(Ok(())));
    assert_eq!(next(&inputs), Input::Joining(JoinState::Connecting));
    let connection = host.accept();
    connection
        .outbox()
        .finish(&Message::Refused(Refusal::Full))
        .unwrap();
    assert_eq!(next(&inputs), Input::Failure(Failure::RoomFull));
    let last = Last::read(data.path()).expect("last.json is kept");
    assert!(
        last.over,
        "a refused guest's game is over, so Continue offers it no more"
    );
    assert!(
        !remote.is_joined(),
        "a refused guest has left as the notice arrives"
    );
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(host.dials.load(Ordering::SeqCst), 1);
}

#[test]
fn leaving_while_a_dial_is_in_progress_does_not_wait_for_it() {
    let data = tempfile::tempdir().expect("a data folder");
    let (sender, inputs) = channel();
    let (hosts, links) = channel();
    let hosts = Mutex::new(hosts);
    let dials = Arc::new(AtomicUsize::new(0));
    // The first dial connects. Every later one blocks until the test sends on `release`.
    let (release, released) = channel::<()>();
    let released = Mutex::new(released);
    let count = Arc::clone(&dials);
    let dial = move |_: &Invite, _: &Attempt| -> Result<Box<dyn Link>, LinkError> {
        if count.fetch_add(1, Ordering::SeqCst) > 0 {
            let _ = released.lock().unwrap().recv_timeout(WAIT);
            return Err(LinkError::Io("unreachable".into()));
        }
        let (guest_end, host_end) = memory::pair();
        let host = Connection::new(host_end, PINGS, WAIT * 6).expect("the host's end runs");
        hosts.lock().unwrap().send(host).unwrap();
        Ok(Box::new(guest_end))
    };
    let mut guest = Guest::new("Bo".into(), Some(data.path().to_owned()), Box::new(dial));
    guest.timing = Timing {
        first: WAIT,
        retry: Duration::from_millis(10),
        window: WAIT,
        slow: Duration::from_millis(20),
        ping: WAIT * 6,
        reply: WAIT,
    };
    let mut remote = Remote::new(guest, Inbox::new(sender, || true));
    let host = FakeHost {
        links,
        reachable: Arc::new(AtomicBool::new(true)),
        dials: Arc::clone(&dials),
    };
    let connection = joined(&mut remote, &inputs, &host);
    drop(connection);
    assert_eq!(next(&inputs), Input::Room(room(false)));
    while dials.load(Ordering::SeqCst) < 2 {
        std::thread::sleep(Duration::from_millis(5));
    }
    // The dial is still blocked, yet leaving answers.
    assert_eq!(
        remote.run(SessionCommand::LeaveRoom),
        Reply::Done(Err(SessionError::Disconnected))
    );
    assert!(!remote.is_joined());
    let _ = release.send(());
}

#[test]
fn a_room_whose_game_ended_is_kept_over_until_the_host_plays_again() {
    let (mut remote, inputs, host, data) = guest(WAIT);
    let connection = joined(&mut remote, &inputs, &host);
    let over = RoomView {
        state: RoomState::Over,
        ..room(true)
    };
    connection
        .outbox()
        .send(&Message::Room(over.clone()))
        .unwrap();
    assert_eq!(next(&inputs), Input::Room(over));
    assert!(Last::read(data.path()).unwrap().over);
    connection
        .outbox()
        .send(&Message::Room(room(true)))
        .unwrap();
    assert_eq!(next(&inputs), Input::Room(room(true)));
    assert!(!Last::read(data.path()).unwrap().over);
    remote.end();
}

#[test]
fn best_of_three_network_guest_can_correct_a_rejected_submission() {
    use vellum_protocol::ipc::SubmitSideboardRequest;
    use vellum_protocol::match_play::{DeckSplit, MatchId, SideboardAccepted, SideboardError};

    let (mut remote, inputs, host, _data) = guest(WAIT);
    let mut connection = joined(&mut remote, &inputs, &host);
    let request = SubmitSideboardRequest {
        match_id: MatchId(3),
        completed_game: 1,
        main: vec![],
        basic_additions: vec![],
    };
    let mut corrected = request.clone();
    corrected.main.push((60, "Island".into()));
    let accepted = SideboardAccepted {
        match_id: corrected.match_id,
        completed_game: 1,
        locked: DeckSplit {
            main: corrected.main.clone(),
            sideboard: vec![],
        },
    };
    let rejected = SideboardError::MainTooSmall { minimum: 60 };
    let replies = [
        (request.clone(), Err(rejected.clone())),
        (corrected.clone(), Ok(accepted.clone())),
    ];
    let answering = std::thread::spawn(move || {
        for (expected, result) in replies {
            let Message::Command { n, command } = connection.receive().unwrap() else {
                panic!("the guest sends a command");
            };
            assert_eq!(command, SeatCommand::SubmitSideboard(expected));
            connection
                .outbox()
                .send(&Message::Reply {
                    n,
                    reply: SeatReply::Sideboard(result),
                })
                .unwrap();
        }
        connection
    });
    assert_eq!(
        remote.run(SessionCommand::SubmitSideboard(request)),
        Reply::Sideboard(Err(rejected))
    );
    assert_eq!(
        remote.run(SessionCommand::SubmitSideboard(corrected)),
        Reply::Sideboard(Ok(accepted))
    );
    let _connection = answering.join().unwrap();
    remote.end();
}
