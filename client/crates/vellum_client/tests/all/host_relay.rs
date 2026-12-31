//! A host whose relay goes away sees the notice once and its room without an invite, and gets the
//! invite back with the relay, over iroh as the installed app connects it
//! (`multiplayer::connect_endpoints`). The same relay carries a guest's throw after a rejoin.

use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use app_client::command::{OpenRoom, Reply, SessionCommand};
use app_client::{Failure, Input, PeerLink};
use vellum_cards::names::{CHAOS_ORB, ISLAND, PLAINS};
use vellum_client::multiplayer::connect_endpoints;
use vellum_client::multiplayer::host::Timing;
use vellum_client::session::{Live, Session};
use vellum_engine::edit::Edit;
use vellum_engine::{Seat, SlotId as _, TurnStep, Zone};
use vellum_host::Inbox;
use vellum_link_iroh::{Endpoints, Network};
use vellum_protocol::multiplayer::{RoomState, RoomView, SeatPlayer};
use vellum_protocol::prompt::{Click, ClickReply, ClickRequest, ShapeBody};
use vellum_protocol::protocol::{Candidate, CandidateIndex, DecisionView, Side, ZoneName};
use vellum_protocol::script::Act;
use vellum_protocol::throw::Release;
use vellum_protocol::{PlayerView, Status};
use vellum_session::{Format, Game, ReplayFile, StartGame, StopsSetting};
use vellum_shell::{Dirs, Profile};
use vellum_test_relay::TestRelay;

/// Long enough for iroh to find the relay again on a busy machine, and a wrong answer fails
/// rather than hangs.
const WAIT: Duration = Duration::from_secs(60);

/// An app on `network` whose data folder is `data`, and the inputs its client is sent.
fn app(data: &Path, network: Network) -> (Live, Receiver<Input>) {
    let (sender, inputs) = channel();
    let dirs = Dirs::new(data, data.join("logs"), &Profile::default());
    let live = Live::new(Some(dirs), Inbox::new(sender, || true));
    let endpoints = Arc::new(Endpoints::new(network));
    let live = connect_endpoints(live, Some(data.to_owned()), endpoints);
    let timing = Timing {
        lost: Duration::from_millis(500),
        ..Timing::default()
    };
    (live.hosting_timing(timing, None), inputs)
}

/// The first room `wanted` accepts, and how many times the host was told it is unreachable
/// before it.
fn room(inputs: &Receiver<Input>, wanted: impl Fn(&RoomView) -> bool) -> (RoomView, usize) {
    let deadline = Instant::now() + WAIT;
    let mut notices = 0;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match inputs.recv_timeout(left).expect("the room is shown") {
            Input::Room(room) if wanted(&room) => return (room, notices),
            Input::Failure(Failure::HostUnreachable) => notices += 1,
            _ => {}
        }
    }
}

#[test]
fn a_host_that_loses_its_relay_is_told_until_it_is_back() {
    let data = tempfile::tempdir().unwrap();
    let relay = TestRelay::start();
    let (port, network) = (relay.port(), relay.network());
    let (mut host, host_inputs) = app(&data.path().join("host"), network.clone());
    let opened = host.run(SessionCommand::OpenRoom(OpenRoom {
        options: vellum_protocol::MatchOptions::default(),
        format: None,
        seats: 2,
        deck: "dimir-hogaak".into(),
        name: "Ada".into(),
    }));
    assert_eq!(opened, Reply::Done(Ok(())));
    let (invited, _) = room(&host_inputs, |room| !room.invite.is_empty());

    drop(relay);
    let (_, notices) = room(&host_inputs, |room| room.invite.is_empty());
    assert_eq!(notices, 1);

    let _relay = TestRelay::start_on(port);
    let (back, notices) = room(&host_inputs, |room| !room.invite.is_empty());
    assert_eq!(notices, 0, "the notice was raised again");
    assert_eq!(back.invite, invited.invite);

    let (mut guest, _guest_inputs) = app(&data.path().join("guest"), network);
    let joined = guest.run(SessionCommand::Join {
        invite: invited.invite,
        name: "Bo".into(),
    });
    assert_eq!(joined, Reply::Done(Ok(())));
    let (_, notices) = room(&host_inputs, |room| {
        matches!(room.seats[1].player, SeatPlayer::Guest { .. })
    });
    assert_eq!(notices, 0, "the notice was raised again");
}

/// The first connection an app is told of.
fn link(inputs: &Receiver<Input>) -> PeerLink {
    let deadline = Instant::now() + WAIT;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if let Input::Links(links) = inputs.recv_timeout(left).expect("a connection is shown")
            && let [link] = &links[..]
        {
            return link.clone();
        }
    }
}

#[test]
fn both_players_are_shown_their_relayed_connection_until_it_ends() {
    let data = tempfile::tempdir().unwrap();
    let relay = TestRelay::start();
    let (mut host, host_inputs) = app(&data.path().join("host"), relay.network());
    host.run(SessionCommand::OpenRoom(OpenRoom {
        options: vellum_protocol::MatchOptions::default(),
        format: None,
        seats: 2,
        deck: "dimir-hogaak".into(),
        name: "Ada".into(),
    }));
    let (opened, _) = room(&host_inputs, |room| !room.invite.is_empty());
    let (mut guest, guest_inputs) = app(&data.path().join("guest"), relay.network());
    guest.run(SessionCommand::Join {
        invite: opened.invite,
        name: "Bo".into(),
    });
    let (to_guest, to_host) = (link(&host_inputs), link(&guest_inputs));
    assert_eq!((to_guest.player.as_str(), to_guest.relayed), ("Bo", true));
    assert_eq!((to_host.player.as_str(), to_host.relayed), ("Ada", true));

    guest.end();
    let deadline = Instant::now() + WAIT;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        let input = host_inputs.recv_timeout(left).expect("the link's end");
        if matches!(&input, Input::Links(links) if links.is_empty()) {
            break;
        }
    }
}

/// The next game view `wanted` accepts from one player's app.
fn game_view(
    inputs: &Receiver<Input>,
    waiting_for: &str,
    wanted: impl Fn(&PlayerView) -> bool,
) -> PlayerView {
    let deadline = Instant::now() + WAIT;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match inputs.recv_timeout(left) {
            Ok(Input::Update(update)) if wanted(&update.view) => return update.view,
            Ok(_) => {}
            Err(error) => panic!("waiting for {waiting_for}: {error}"),
        }
    }
}

fn throw_decision(view: &PlayerView) -> Option<&DecisionView> {
    match &view.status {
        Status::Deciding { decision }
            if matches!(decision.prompt.body, ShapeBody::Throw { .. }) =>
        {
            Some(decision)
        }
        _ => None,
    }
}

/// Deal to the guest's main phase and set up two permanents for the throw to hit.
/// The game's normal decisions activate the card and aim it at the host.
fn set_up_throw(game: &mut Game) -> PlayerView {
    let mut set_up = false;
    for _ in 0..50 {
        while game.next_view().is_some() {}
        let seat = game.open().unwrap().decider().unwrap();
        if !set_up && seat == Seat::P1 && game.state().turn().step() == TurnStep::PrecombatMain {
            for (owner, name) in [
                (Seat::P0, ISLAND),
                (Seat::P0, PLAINS),
                (Seat::P1, PLAINS),
                (Seat::P1, CHAOS_ORB),
            ] {
                let state = game.state();
                let slot = state
                    .library(owner)
                    .iter()
                    .copied()
                    .find(|&slot| state.definition_name(game.table(), slot) == name)
                    .expect("the test card is in its owner's library");
                game.edit(
                    Edit::Move {
                        object: slot.to().unwrap(),
                        zone: Zone::Battlefield,
                        position: None,
                    },
                    false,
                )
                .unwrap();
            }
            set_up = true;
        }

        let view = game.view_for(seat);
        if throw_decision(&view).is_some() {
            assert_eq!(seat, Seat::P1);
            return game.view();
        }
        let Status::Deciding { decision } = &view.status else {
            panic!("seat {seat:?} has no decision: {:?}", view.status);
        };
        let index = if set_up && seat == Seat::P1 {
            decision.candidates.iter().position(|candidate| {
                matches!(
                    candidate.option,
                    Candidate::Activate { .. }
                        | Candidate::Player {
                            player: Side::OPPONENT
                        }
                )
            })
        } else {
            None
        };
        let index = CandidateIndex(u16::try_from(index.unwrap_or(0)).unwrap());
        game.choose(game.answer(decision.id, index).unwrap());
    }
    panic!("the guest never got a throw prompt");
}

fn rejoin(data: &Path, relay: &TestRelay) -> (Live, Receiver<Input>) {
    let (mut guest, inputs) = app(data, relay.network());
    assert_eq!(
        guest.run(SessionCommand::Rejoin { name: "Bo".into() }),
        Reply::Done(Ok(()))
    );
    (guest, inputs)
}

/// Saves a room with the guest seated and a game dealt from decks containing the test cards.
fn save_throw_room(host_data: &Path, guest_data: &Path, relay: &TestRelay) {
    let (mut host, host_inputs) = app(host_data, relay.network());
    let (mut guest, guest_inputs) = app(guest_data, relay.network());
    let deck = "dimir-hogaak";
    assert_eq!(
        host.run(SessionCommand::OpenRoom(OpenRoom {
            options: vellum_protocol::MatchOptions::default(),
            format: None,
            seats: 2,
            deck: deck.into(),
            name: "Ada".into(),
        })),
        Reply::Done(Ok(()))
    );
    let (opened, _) = room(&host_inputs, |room| !room.invite.is_empty());
    assert_eq!(
        guest.run(SessionCommand::Join {
            invite: opened.invite,
            name: "Bo".into()
        }),
        Reply::Done(Ok(()))
    );
    room(&guest_inputs, |room| room.you == 1);
    assert!(link(&host_inputs).relayed);
    for command in [
        SessionCommand::PickDeck(deck.into()),
        SessionCommand::Ready(true),
    ] {
        assert_eq!(guest.run(command), Reply::Done(Ok(())));
    }
    room(&host_inputs, |room| room.seats[1].ready);
    assert_eq!(host.run(SessionCommand::StartRoom), Reply::Started(Ok(())));
    let save = host.sessions().status().replay.unwrap();

    // Room deck choices come from the built-in lists. Keep the room and its seated guest
    // while replacing the save with a game dealt from decks that contain the test cards.
    guest.end();
    host.end();
    drop((guest, host));
    let start = StartGame {
        seed: 7,
        format: Format::CONSTRUCTED,
        decks: vec![
            vec![(30, ISLAND.into()), (30, PLAINS.into())],
            vec![(59, PLAINS.into()), (1, CHAOS_ORB.into())],
        ],
        humans: vec![Seat::P0, Seat::P1],
        agents: Vec::new(),
        stops: StopsSetting::SMART,
        sideboards: Vec::new(),
        ante: false,
        supplements: Vec::new(),
    };
    ReplayFile::dealt(&start).save(&save).unwrap();
}

#[test]
fn a_rejoined_guest_throws_over_the_relay() {
    let data = tempfile::tempdir().unwrap();
    let relay = TestRelay::start();
    let (host_data, guest_data) = (data.path().join("host"), data.path().join("guest"));
    save_throw_room(&host_data, &guest_data, &relay);

    let (mut host, host_inputs) = app(&host_data, relay.network());
    assert_eq!(host.run(SessionCommand::ResumeRoom), Reply::Done(Ok(())));
    let (mut guest, guest_inputs) = rejoin(&guest_data, &relay);
    room(&guest_inputs, |room| {
        matches!(room.state, RoomState::Playing { .. })
    });
    host.sessions()
        .with_game_and_publish(WAIT, |game| ((), Some(set_up_throw(game))))
        .unwrap();
    let first = game_view(&guest_inputs, "the guest's throw prompt", |view| {
        throw_decision(view).is_some()
    });

    // End the guest app at the prompt and reopen it with the same multiplayer identity.
    guest.end();
    drop(guest);
    room(&host_inputs, |room| {
        matches!(room.state, RoomState::Playing { .. }) && !room.seats[1].connected
    });
    let (mut guest, guest_inputs) = rejoin(&guest_data, &relay);
    let resumed = game_view(&guest_inputs, "the rejoined guest's throw prompt", |view| {
        throw_decision(view).is_some()
    });
    let decision = throw_decision(&resumed).unwrap();
    let before = throw_decision(&first).unwrap();
    assert_eq!(decision.id, before.id);
    assert_eq!(decision.prompt, before.prompt);
    let ShapeBody::Throw { mat, practice, .. } = &decision.prompt.body else {
        unreachable!("the guest is at the throw prompt");
    };
    assert_eq!(*practice, Some(3));
    assert_eq!(mat.len(), 2);
    assert!(mat.iter().all(|slot| resumed.battlefield.contains(slot)));

    // One full turn of the card lands in the middle of both permanents.
    let release = Release {
        x: 0,
        y: 7500,
        vx: 0,
        vy: -500,
        yaw: 0,
    };
    let request = ClickRequest {
        decision: decision.id,
        revision: decision.prompt.revision,
        click: Click::Throw { release },
    };
    assert_eq!(
        guest.run(SessionCommand::Click(request)),
        Reply::Click(Ok(ClickReply::Answered))
    );

    let watched = game_view(&host_inputs, "the host's throw animation", |view| {
        view.script.iter().flat_map(|script| script.beats.iter().flatten()).any(|step| {
            matches!(
                &step.act,
                Act::Throw { object, mat: shown, release: thrown }
                    if Some(object.slot) == decision.source && shown == mat && *thrown == release
            )
        })
    });
    let destroyed = |view: &PlayerView| {
        mat.iter().all(|slot| {
            view.objects
                .iter()
                .any(|card| card.slot == *slot && card.zone == ZoneName::Graveyard)
        })
    };
    let host_after = if destroyed(&watched) {
        watched
    } else {
        game_view(&host_inputs, "the host's result", destroyed)
    };
    let guest_after = game_view(&guest_inputs, "the guest's result", destroyed);
    assert_eq!(host_after.battlefield, guest_after.battlefield);
    assert_eq!(
        guest_after.battlefield.len(),
        1,
        "the guest's land survives"
    );
    guest.end();
    host.end();
}
