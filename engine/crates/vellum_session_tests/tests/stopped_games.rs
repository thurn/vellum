//! A game whose thread panics: the session journals the panic, forgets the game and tells its
//! caller, and the game resumes from its saved file. A game that ends any other way tells the
//! caller nothing.

use std::cell::Cell;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};

use vellum_cards::CARDS;
use vellum_cards::decks::test_deck;
use vellum_session::journal::{self, Level};
use vellum_session::prompt::{Click, ClickReply, ClickRequest};
use vellum_session::{
    AbandonOutcome, CandidateIndex, DecisionId, GameUpdate, PauseError, PlayerView, SessionError,
    SessionId, Sessions, StartGame, Status, StopsSetting, ThreadState, fault,
};
use vellum_threads::{Handle, spawn_named};

/// A limit that only a hung session reaches, far beyond any machine's time for these games.
const HANG: Duration = Duration::from_secs(120);

fn start(seed: u64) -> StartGame {
    let deck: Vec<(u8, String)> = test_deck(seed)
        .list
        .iter()
        .map(|&(n, name)| (n, name.to_owned()))
        .collect();
    StartGame {
        format: vellum_session::Format::CONSTRUCTED,
        seed,
        decks: vec![deck.clone(), deck],
        humans: vec![vellum_session::Seat::P0],
        agents: StartGame::others(2, &[vellum_session::Seat::P0], "random"),
        stops: StopsSetting::SMART,
        sideboards: Vec::new(),
        ante: false,
        supplements: Vec::new(),
    }
}

/// The next view of game `session` that asks the human something or ends the game.
fn to_decision(views: &Receiver<GameUpdate>, session: SessionId) -> PlayerView {
    loop {
        let update = views
            .recv_timeout(HANG)
            .expect("the session appears hung: it emitted no view within the hang limit");
        if update.session == session
            && matches!(
                update.view.status,
                Status::Deciding { .. } | Status::Over { .. }
            )
        {
            return update.view;
        }
    }
}

/// Waits until every game thread of dropped sessions has ended, and returns the sessions their
/// stop callback was called with. Each thread holds the callback, so its channel disconnects
/// only once the last thread is gone.
fn stops_after_drop(sessions: Sessions, stops: &Receiver<SessionId>) -> Vec<SessionId> {
    drop(sessions);
    let mut seen = Vec::new();
    loop {
        match stops.recv_timeout(HANG) {
            Ok(session) => seen.push(session),
            Err(RecvTimeoutError::Disconnected) => return seen,
            Err(RecvTimeoutError::Timeout) => panic!("a game thread did not end"),
        }
    }
}

#[test]
fn a_game_whose_thread_panics_is_forgotten_and_resumes_from_its_save() {
    let dir = std::env::temp_dir().join(format!("vellum-stopped-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (sent, views) = channel();
    let (stopped, stops) = channel();
    let sessions = Sessions::new(&CARDS, Some(dir.clone()), move |u| sent.send(u).unwrap())
        .with_stopped(move |session| stopped.send(session).unwrap());
    fault::panic_in_next_decision();
    let session = sessions
        .start_game(&start(0xFA_0001), Some("random"))
        .unwrap();
    assert_eq!(stops.recv_timeout(HANG), Ok(session), "the caller is told");

    assert!(
        journal::recent(journal::CAPACITY).iter().any(|r| {
            r.level == Level::Error
                && r.source == "session"
                && r.data["session"] == session.0
                && r.data["panic"]
                    .as_str()
                    .is_some_and(|p| p.contains("a test fault"))
        }),
        "the journal holds the panic"
    );
    let dead = DecisionId { session, seq: 1 };
    assert_eq!(
        sessions.choose(dead, CandidateIndex(0)),
        Err(SessionError::Ended)
    );
    assert_eq!(sessions.current(), None, "the dead game is forgotten");

    // The game saved before its stand-in's decision resumes from that save in a new session.
    let resumed = sessions
        .resume_latest()
        .session
        .expect("the saved game resumes");
    assert_ne!(resumed, session);
    assert!(matches!(
        to_decision(&views, resumed).status,
        Status::Deciding { .. }
    ));
    assert_eq!(
        stops_after_drop(sessions, &stops),
        Vec::new(),
        "called once"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_replaced_or_conceded_game_does_not_call_the_stop_callback() {
    let (sent, views) = channel();
    let (stopped, stops) = channel();
    let sessions = Sessions::new(&CARDS, None, move |u| sent.send(u).unwrap())
        .with_stopped(move |session| stopped.send(session).unwrap());
    let replaced = sessions.start_game(&start(0xFA_0002), None).unwrap();
    to_decision(&views, replaced);
    let conceded = sessions.start_game(&start(0xFA_0003), None).unwrap();
    to_decision(&views, conceded);
    sessions.concede(conceded).unwrap();
    assert!(matches!(
        to_decision(&views, conceded).status,
        Status::Over { .. }
    ));
    assert_eq!(stops_after_drop(sessions, &stops), Vec::new());
}

#[test]
fn a_queued_click_returns_when_the_game_panics() {
    blocked_edit(Recovery::Panic);
}

#[test]
fn a_queued_click_allows_abandon_and_a_late_panic_leaves_the_resumed_game_alone() {
    blocked_edit(Recovery::AbandonThenPanic);
}

#[test]
fn a_late_view_after_abandon_does_not_replace_the_resumed_games_snapshot() {
    blocked_edit(Recovery::AbandonThenPublish);
}

#[derive(Clone, Copy, PartialEq)]
enum Recovery {
    Panic,
    AbandonThenPanic,
    AbandonThenPublish,
}

/// Hold an edit on the game thread while a click or recovery runs. The edit can publish
/// a view or panic only once the test releases it.
fn blocked_edit(recovery: Recovery) {
    let dir = tempfile::tempdir().unwrap();
    let (sent, views) = channel();
    let (stopped, stops) = channel();
    let sessions = Arc::new(
        Sessions::new(&CARDS, Some(dir.path().to_owned()), move |u| {
            sent.send(u).unwrap();
        })
        .with_stopped(move |session| stopped.send(session).unwrap()),
    );
    sessions.enable_inspect();
    let old = sessions.start_game(&start(0xFA_0004), None).unwrap();
    let Status::Deciding { decision } = to_decision(&views, old).status else {
        panic!("expected an open decision");
    };

    let (entered, ready) = channel();
    let (release, released) = channel();
    let (alive, exited) = channel();
    let editor = Arc::clone(&sessions);
    let edit = spawn_named("blocked edit", move || {
        editor.with_game_and_publish(HANG, move |game| {
            // Abandon drops the join handle. The sender disconnects at thread exit, after
            // the session has handled the panic or published the view.
            thread_local! {
                static ALIVE: Cell<Option<Sender<()>>> = const { Cell::new(None) };
            }
            ALIVE.set(Some(alive));
            let view = game.set_stops(StopsSetting::SMART).unwrap();
            entered.send(()).unwrap();
            released.recv_timeout(HANG).unwrap();
            match recovery {
                Recovery::Panic | Recovery::AbandonThenPanic => panic!("panic during edit"),
                Recovery::AbandonThenPublish => ((), Some(view)),
            }
        })
    });
    ready.recv_timeout(HANG).unwrap();

    let click = (recovery != Recovery::AbandonThenPublish).then(|| {
        let request = ClickRequest {
            decision: decision.id,
            revision: decision.prompt.revision,
            click: Click::Entry { index: 0 },
        };
        queue_click(Arc::clone(&sessions), request)
    });

    if recovery == Recovery::Panic {
        release.send(()).unwrap();
        assert_eq!(stops.recv_timeout(HANG), Ok(old));
        assert_eq!(sessions.status().thread_state, ThreadState::Panicked);
        assert_eq!(sessions.current(), None);
    } else {
        assert_eq!(
            sessions.abandon(Duration::ZERO),
            AbandonOutcome::Leaked {
                session: old,
                leaked_threads: 1
            }
        );
        let resumed = sessions.resume_latest().session.unwrap();
        assert_ne!(resumed, old);
        to_decision(&views, resumed);
        // Keep the new game paused so a late change to WaitingForHuman is visible.
        let _pause = sessions.pause(HANG).unwrap();
        let inspect = sessions.inspect_snapshot().unwrap();
        let before = sessions.status();
        assert_eq!(before.session, Some(resumed));
        assert_eq!(before.thread_state, ThreadState::Paused);
        release.send(()).unwrap();
        assert_eq!(
            exited.recv_timeout(HANG),
            Err(RecvTimeoutError::Disconnected)
        );
        let after = sessions.status();
        assert_eq!(after.session, Some(resumed));
        assert_eq!(after.thread_state, ThreadState::Paused);
        assert_eq!(after.open_decision, before.open_decision);
        assert_eq!(after.last_panic, before.last_panic);
        assert!(Arc::ptr_eq(&inspect, &sessions.inspect_snapshot().unwrap()));
        assert!(stops.try_recv().is_err());
    }
    if let Some(click) = click {
        assert_eq!(click.join().unwrap(), Err(SessionError::Ended));
        assert_eq!(edit.join().unwrap(), Err(PauseError::Ended));
    } else {
        edit.join().unwrap().unwrap();
    }
    sessions.close();
}

/// The command journal records acceptance once the click is in the queue. Starting
/// the caller alone would let recovery race ahead of the click.
fn queue_click(
    sessions: Arc<Sessions>,
    request: ClickRequest,
) -> Handle<Result<ClickReply, SessionError>> {
    let name = format!("queued click {:?}", std::thread::current().id());
    let click = spawn_named(name.clone(), move || sessions.click(request));
    let deadline = Instant::now() + HANG;
    while !journal::recent(journal::CAPACITY).iter().any(|record| {
        record.thread.as_ref() == Some(&name)
            && record.source == "command"
            && record.message == "click"
    }) {
        assert!(Instant::now() < deadline, "the click was never queued");
        std::thread::yield_now();
    }
    click
}

#[test]
fn best_of_three_score_ignores_stops_and_stalls() {
    use vellum_engine::{Outcome, StallReason};
    use vellum_protocol::match_play::{MatchId, MatchPhase};
    use vellum_session::{MatchState, ReplayFile, Seat};

    let game = SessionId(4);
    let mut state = MatchState::new(MatchId(1), game, start(42)).unwrap();
    let mut replay = ReplayFile::dealt(&state.opening);
    replay.chooser = Some(1);
    assert!(!state.score(game, None, &replay));
    assert!(!state.score(game, Some(Outcome::Stalled(StallReason::Turns)), &replay));
    assert!(!state.score(game, Some(Outcome::Win(Seat::P2)), &replay));
    assert_eq!(state.phase, MatchPhase::Playing);
    assert!(state.results.is_empty());
    assert_eq!(state.wins, [0, 0]);
    assert!(state.score(game, Some(Outcome::Win(Seat::P0)), &replay));
    assert_eq!(state.wins, [1, 0]);
}
