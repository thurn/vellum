//! Every path that replaces the host's game while its room plays hands the new game to the
//! room, whose guests stay connected and play on: the host's console `rewind`, a launch in
//! recovery mode whose console `resume` reopens the room, and a resume after the hosted game's
//! engine panicked. A joined guest's console refuses to rewind or resume, because only the
//! host's app runs the game.

use std::path::Path;
use std::sync::mpsc::{Receiver, channel};
use std::time::Instant;

use app_client::command::{Reply, SessionCommand};
use app_client::{Client, Config, Input};
use kit_ui::input::Input as DeviceInput;
use kit_ui::input::{Insets, Size};
use vellum_client::console::ConsoleService;
use vellum_client::multiplayer::{Attempt, Guest};
use vellum_client::session::{Live, Session};
use vellum_host::Inbox;
use vellum_link::{Connection, Invite, Link, LinkError, memory};
use vellum_protocol::ipc::ChooseRequest;
use vellum_protocol::multiplayer::{Message, RoomState, SeatCommand, SeatReply};
use vellum_protocol::protocol::{CandidateIndex, DecisionId, Status};
use vellum_protocol::{SessionId, StartRequest};
use vellum_shell::{Dirs, Profile};
use vellum_update::RecoveryReason;

use super::multiplayer_host::{Host, INVITE, STEP, WAIT, host, next, started, until, welcomed};

fn choose(decision: DecisionId) -> ChooseRequest {
    ChooseRequest {
        decision,
        index: CandidateIndex(0),
        continuation: None,
    }
}

/// A console on `live`'s session, and the inputs it sends the client.
fn console(live: &Live, data: &Path) -> (ConsoleService, Receiver<Input>) {
    let (sender, inputs) = channel();
    let console = ConsoleService::new(
        live.console_sessions(),
        Inbox::new(sender, || true),
        Some(data.join("replays")),
    );
    (console, inputs)
}

/// Plays the game that replaced `old` until the host accepts the guest's answer to one of its
/// decisions, the host answering its own with their first candidate meanwhile. Returns the
/// game the guest played on in.
fn guest_plays_on(host: &mut Host, guest: &Connection<Message>, old: SessionId) -> SessionId {
    let deadline = Instant::now() + WAIT;
    let (mut session, mut sent, mut answered) = (None, None, Vec::new());
    let mut n = 9000;
    while Instant::now() < deadline {
        if let Some(update) = host.live.sessions().current()
            && update.session != old
            && let Status::Deciding { decision } = update.view.status
            && !answered.contains(&decision.id)
        {
            answered.push(decision.id);
            host.live.run(SessionCommand::Choose(choose(decision.id)));
        }
        match guest.receive_timeout(STEP) {
            Ok(Some(Message::Update(update))) if update.session != old => {
                session = Some(update.session);
                if let Status::Deciding { decision } = update.view.status {
                    n += 1;
                    let command = SeatCommand::Choose(choose(decision.id));
                    guest
                        .outbox()
                        .send(&Message::Command { n, command })
                        .unwrap();
                    sent = Some(n);
                }
            }
            Ok(Some(Message::Reply {
                n: replied,
                reply: SeatReply::DecisionAction { result: Ok(()), .. },
            })) if Some(replied) == sent => {
                return session.expect("the guest answered a view of the new game");
            }
            Ok(_) => {}
            Err(error) => panic!("the guest's link closed: {error}"),
        }
    }
    panic!("the guest did not play on in the game that replaced {old:?}");
}

#[test]
fn the_hosts_console_rewinds_the_hosted_game_and_its_guest_plays_on() {
    let data = tempfile::tempdir().unwrap();
    let (mut host, guest) = started(data.path());
    let first = host.deciding(&guest);
    host.live.run(SessionCommand::Choose(choose(first)));
    host.deciding(&guest);
    let old = (host.live.sessions().status().session).expect("the room's game plays");

    let (console, _inputs) = console(&host.live, data.path());
    let reply = console.run("rewind decision 1");
    assert!(reply.ok, "{}", reply.to_plain_text());
    let rewound = (host.live.sessions().status().session).expect("the rewound game plays");
    assert_ne!(rewound, old);

    assert_eq!(guest_plays_on(&mut host, &guest, old), rewound);
    host.room(|room| room.state == RoomState::Playing { session: rewound });
    host.live.end();
}

#[test]
fn recovery_mode_resumes_the_hosted_game_with_its_room_open() {
    let data = tempfile::tempdir().unwrap();
    let (mut host, guest) = started(data.path());
    host.deciding(&guest);
    drop(guest);
    host.live.end();
    let keys = host.keys.lock().unwrap().clone();

    let mut again = self::host(data.path(), None);
    again.live = again.live.with_recovery_mode(true);
    again.live.begin();
    let suggested =
        vellum_client::recovery::suggested_commands(RecoveryReason::FrameHang, data.path());
    assert_eq!(suggested[0], "resume");
    let (console, inputs) = console(&again.live, data.path());
    let reply = console.run(suggested[0]);
    assert!(reply.ok, "{}", reply.to_plain_text());
    let asked = inputs
        .recv_timeout(WAIT)
        .expect("the console asks the client");
    assert_eq!(asked, Input::ResumeRoom);

    // The client sends the session the command that reopens the room.
    let mut client = Client::new(crate::test_data::data(), Config::LARGEST);
    client.handle(Input::Device(DeviceInput::Surface {
        size: Size {
            width: 1600.0,
            height: 900.0,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    }));
    client.handle(asked);
    let command = client.next_command().expect("the client sends a command");
    assert_eq!(command, SessionCommand::ResumeRoom);
    assert_eq!(again.live.run(command), Reply::Done(Ok(())));
    assert_eq!(*again.keys.lock().unwrap(), keys);

    let back = again.dial(1, "Bo");
    let (seat, room) = welcomed(&back);
    assert_eq!(seat, 1);
    assert!(matches!(room.state, RoomState::Playing { .. }));
    assert!(matches!(next(&back), Message::Update(_)));
    again.live.end();
}

#[test]
fn a_panic_in_the_hosted_game_keeps_its_guest_until_the_host_resumes() {
    let data = tempfile::tempdir().unwrap();
    // The game `started` starts on this thread panics when the host's stand-in decides.
    vellum_session::fault::panic_in_next_decision();
    let (mut host, guest) = started(data.path());
    let decision = host.deciding(&guest);
    let old = (host.live.sessions().status().session).expect("the room's game plays");
    let _ = host.live.sessions().delegate(decision);
    let deadline = Instant::now() + WAIT;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        let input =
            (host.inputs.recv_timeout(left)).expect("the host is told that its game stopped");
        if let Input::GameStopped(stopped) = input {
            assert_eq!(stopped, old);
            break;
        }
    }

    // The guest is still connected, and the host still answers it.
    let command = SeatCommand::Choose(choose(decision));
    guest
        .outbox()
        .send(&Message::Command { n: 1, command })
        .unwrap();
    until(&guest, |m| matches!(m, Message::Reply { n: 1, .. }));

    // The client's Resume resumes the room's game in the room still open.
    assert_eq!(host.live.run(SessionCommand::Resume), Reply::Done(Ok(())));
    assert_eq!(
        host.keys.lock().unwrap().len(),
        1,
        "the room was not reopened"
    );
    let resumed = guest_plays_on(&mut host, &guest, old);
    assert_ne!(resumed, old);
    host.room(|room| room.state == RoomState::Playing { session: resumed });
    host.live.end();
}

#[test]
fn a_joined_guests_console_refuses_to_rewind_or_resume() {
    let data = tempfile::tempdir().unwrap();
    let (host_data, guest_data) = (data.path().join("host"), data.path().join("guest"));
    let mut host = host(&host_data, None);
    host.open(2);
    let links = host.links.clone();
    let (sender, inputs) = channel();
    let dirs = Dirs::new(&guest_data, guest_data.join("logs"), &Profile::default());
    let folder = guest_data.clone();
    let mut guest = Live::new(Some(dirs), Inbox::new(sender, || true)).joining_as(move || {
        let links = links.clone();
        let dial = move |_: &Invite, _: &Attempt| -> Result<Box<dyn Link>, LinkError> {
            let (guest_end, host_end) = memory::pair();
            (links.send(Box::new(host_end.with_peer_key([1; 32]))))
                .map_err(|_| LinkError::Closed)?;
            Ok(Box::new(guest_end))
        };
        Guest::new(String::new(), Some(folder.clone()), Box::new(dial))
    });
    // A single-player game of the guest's own, which a rewind or resume on this app would
    // replace while it plays the host's game.
    let start = StartRequest {
        mode: None,
        match_length: vellum_protocol::MatchLength::One,
        agent: "random".into(),
        seed: Some(7),
        fair: false,
        deck: vellum_protocol::RANDOM_DECK.into(),
        opponent_deck: None,
        work: None,
        format: None,
        opponents: None,
        ante: false,
    };
    assert_eq!(
        guest.run(SessionCommand::Start(start)),
        Reply::Started(Ok(()))
    );
    let join = SessionCommand::Join {
        invite: INVITE.link(),
        name: "Bo".into(),
    };
    assert_eq!(guest.run(join), Reply::Done(Ok(())));
    // The guest has joined once its own client is shown the room.
    while !matches!(inputs.recv_timeout(WAIT).expect("the room"), Input::Room(_)) {}

    let (console, _inputs) = console(&guest, &guest_data);
    for line in ["rewind decision 1", "resume"] {
        let reply = console.run(line);
        let text = reply.to_plain_text();
        assert!(
            !reply.ok && text.contains("a guest cannot rewind or resume"),
            "{line}: {text}"
        );
    }
    guest.end();
    host.live.end();
}

#[test]
fn best_of_three_rejoin_keeps_a_guest_lock_and_expires_only_the_host() {
    use super::multiplayer_host::{
        guest_match, host_break, send_split, split_reply, start_pair, submission,
    };
    use std::sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    };
    use std::time::Duration;
    use vellum_protocol::{MatchLength, MatchOptions, match_play::MatchPhase};

    let data = tempfile::tempdir().unwrap();
    let clock = Arc::new(AtomicU64::new(0));
    let start = Instant::now();
    let make = || {
        let mut app = host(data.path(), None);
        let time = Arc::clone(&clock);
        app.live = app
            .live
            .room_seed(29)
            .room_clock(move || start + Duration::from_secs(time.load(Ordering::SeqCst)));
        app
    };
    let options = MatchOptions {
        match_length: MatchLength::BestOfThree,
        ante: false,
    };
    let (mut original, guest) = start_pair(make(), options, "legacy-doomsday");
    let (first, _) = guest_match(&guest, MatchPhase::Playing);
    assert_eq!(
        original.live.run(SessionCommand::Concede(first)),
        Reply::Done(Ok(()))
    );
    assert_eq!(host_break(&original).remaining_ms, Some(140_000));
    assert_eq!(
        guest_match(&guest, MatchPhase::Sideboarding).1.remaining_ms,
        Some(140_000)
    );
    clock.store(40, Ordering::SeqCst);
    assert_eq!(host_break(&original).remaining_ms, Some(100_000));
    drop(guest);
    original.live.end();

    let mut restored = make();
    assert_eq!(
        restored.live.run(SessionCommand::ResumeRoom),
        Reply::Done(Ok(()))
    );
    let guest = restored.dial(1, "Bo");
    assert_eq!(welcomed(&guest).0, 1);
    let (_, editing) = guest_match(&guest, MatchPhase::Sideboarding);
    assert_eq!(editing.remaining_ms, Some(100_000));
    let mut request = submission(&editing);
    request
        .main
        .push((1, editing.sideboard.unwrap().opening.sideboard[0].1.clone()));
    send_split(&guest, 1, &request);
    let accepted = split_reply(&guest, 1).unwrap();
    drop(guest);
    restored.live.end();

    let mut resumed = make();
    assert_eq!(
        resumed.live.run(SessionCommand::ResumeRoom),
        Reply::Done(Ok(()))
    );
    let back = resumed.dial(1, "Bo");
    assert_eq!(welcomed(&back).0, 1);
    let (_, locked) = guest_match(&back, MatchPhase::Sideboarding);
    assert!(locked.readiness.you && !locked.readiness.opponent);
    assert_eq!(locked.sideboard.unwrap().locked, Some(accepted.locked));
    let local = submission(&host_break(&resumed));
    clock.store(140, Ordering::SeqCst);
    assert!(matches!(
        resumed.live.run(SessionCommand::SubmitSideboard(local)),
        Reply::Sideboard(Err(_))
    ));
    let (second, view) = guest_match(&back, MatchPhase::Playing);
    assert_eq!(view.game_number, 2);
    assert_eq!(view.remaining_ms, None);
    let again = resumed.dial(1, "Bo");
    assert_eq!(welcomed(&again).0, 1);
    assert_eq!(guest_plays_on(&mut resumed, &again, first), second);
    resumed.live.end();
}
