//! Tests for the `inspect` console commands (`board`, `zone`, `stack`, `pending`, `effects`,
//! `triggers`, `events`, `replay`, `find`, `check`, `diff`), snapshot-backed `Object`
//! completion, spin-fault resilience, panicking-save checkpoint inspection, and `diff`.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use app_client::Input;
use vellum_client::console::ConsoleService;
use vellum_client::sync::{BUDGET, SyncSession};
use vellum_host::Inbox;
use vellum_session::protocol::{CandidateIndex, PlayerView, Status};
use vellum_session::{GameUpdate, Sessions, fault, start_game};
use vellum_shell::{Dirs, Profile};

fn temp_dirs(label: &str) -> (PathBuf, Dirs) {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!(
        "vellum-console-inspect-{}-{n}-{label}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    let dirs = Dirs::new(&root, root.join("logs"), &Profile::default());
    (root, dirs)
}

fn dummy_inbox() -> Inbox {
    let (tx, _rx) = channel::<Input>();
    Inbox::new(tx, || true)
}

fn wait_for_decision(rx: &Receiver<GameUpdate>, timeout: Duration) -> GameUpdate {
    let deadline = Instant::now() + timeout;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        assert!(!remaining.is_zero(), "timed out waiting for decision view");
        let update = rx
            .recv_timeout(remaining)
            .expect("game update channel closed while waiting for decision");
        if matches!(update.view.status, Status::Deciding { .. }) {
            return update;
        }
    }
}

struct DisarmFaults;
impl Drop for DisarmFaults {
    fn drop(&mut self) {
        fault::disarm_panic_on_answer();
        fault::disarm_panic_on_battlefield_step();
    }
}

#[test]
fn inspect_commands_and_hidden_marker_on_two_player_game() {
    let mut sync = SyncSession::new("legacy-jeskai-control", "random", 7).expect("start game");
    let mut last_view: Option<PlayerView> = None;
    for input in sync.take() {
        if let Input::Update(update) = input {
            last_view = Some(update.view);
        }
    }
    let service = ConsoleService::for_sessions(sync.sessions(), sync.inbox(), None);
    if let Some(view) = last_view {
        service.set_last_view(view);
    }

    // Advance a few decisions so the game has turns, events, and cards in multiple zones.
    for _ in 0..4 {
        let reply = service.run("pass");
        if !reply.ok {
            let _ = service.run("choose 0");
        }
    }

    let board = service.run("board");
    assert!(board.ok, "board failed: {}", board.to_plain_text());
    let board_text = board.to_plain_text();
    assert!(board_text.contains("state at decision"), "{board_text}");
    assert!(board_text.contains("Turn "), "{board_text}");
    assert!(
        board_text.contains("(shows hidden information)"),
        "expected hidden marker on full board: {board_text}"
    );

    let board_you = service.run("board you");
    assert!(
        board_you.ok,
        "board you failed: {}",
        board_you.to_plain_text()
    );

    let opp_hand = service.run("zone opponent hand");
    assert!(
        opp_hand.ok,
        "zone opponent hand failed: {}",
        opp_hand.to_plain_text()
    );
    assert!(
        opp_hand
            .to_plain_text()
            .contains("(shows hidden information)"),
        "expected hidden marker on opponent hand: {}",
        opp_hand.to_plain_text()
    );

    let your_lib = service.run("zone you library");
    assert!(
        your_lib.ok,
        "zone you library failed: {}",
        your_lib.to_plain_text()
    );
    assert!(
        your_lib
            .to_plain_text()
            .contains("(shows hidden information)"),
        "expected hidden marker on library: {}",
        your_lib.to_plain_text()
    );

    let your_gy = service.run("zone you graveyard");
    assert!(
        your_gy.ok,
        "zone you graveyard failed: {}",
        your_gy.to_plain_text()
    );
    assert!(
        !your_gy
            .to_plain_text()
            .contains("(shows hidden information)"),
        "graveyard should not mark hidden info: {}",
        your_gy.to_plain_text()
    );

    for cmd in [
        "stack",
        "pending",
        "effects",
        "triggers",
        "events 10",
        "replay 10",
        "check",
    ] {
        let reply = service.run(cmd);
        assert!(reply.ok, "{cmd} failed: {}", reply.to_plain_text());
        let text = reply.to_plain_text();
        assert!(text.contains("state at decision"), "{cmd}: {text}");
        assert!(
            !text.contains("(shows hidden information)"),
            "{cmd} unexpectedly marked hidden info: {text}"
        );
    }

    let check = service.run("check");
    assert!(
        check.to_plain_text().contains("all invariants hold"),
        "{}",
        check.to_plain_text()
    );

    service.close();
}

#[test]
fn find_command_searches_hidden_zones_and_marks_hidden_info() {
    let sync = SyncSession::new("legacy-jeskai-control", "random", 7).expect("start game");
    let service = ConsoleService::for_sessions(sync.sessions(), sync.inbox(), None);

    let found = service.run("find Island");
    assert!(found.ok, "find failed: {}", found.to_plain_text());
    let found_text = found.to_plain_text();
    assert!(found_text.contains("Island"), "{found_text}");
    assert!(
        found_text.contains("(shows hidden information)"),
        "{found_text}"
    );

    service.close();
}

#[test]
fn object_completion_covers_hidden_zones_from_snapshot() {
    let sync = SyncSession::new("legacy-jeskai-control", "random", 7).expect("start game");
    let service = ConsoleService::for_sessions(sync.sessions(), sync.inbox(), None);

    let completions = service.complete("object ", "object ".len());
    assert!(
        !completions.items.is_empty(),
        "expected object completions from snapshot"
    );
    assert!(
        completions
            .items
            .iter()
            .any(|item| item.detail.contains("Library") || item.detail.contains("Hand")),
        "expected hidden-zone object completions, got: {:?}",
        completions.items
    );

    service.close();
}

#[test]
fn diff_reports_changed_field_in_client_last_view() {
    let mut sync = SyncSession::new("legacy-jeskai-control", "random", 9).expect("start game");
    let mut view = None;
    for input in sync.take() {
        if let Input::Update(update) = input {
            view = Some(update.view);
        }
    }
    let mut view = view.expect("initial PlayerView");
    view.players.you_mut().life = 7;

    let service = ConsoleService::for_sessions(sync.sessions(), sync.inbox(), None);
    service.set_last_view(view);

    let reply = service.run("diff");
    assert!(reply.ok, "diff failed: {}", reply.to_plain_text());
    let text = reply.to_plain_text();
    assert!(text.contains("players.you.life"), "{text}");
    assert!(text.contains("client=7"), "{text}");

    service.close();
}

#[test]
fn inspect_answers_with_age_while_game_thread_spins() {
    let (root, dirs) = temp_dirs("spin");
    let replays_dir = dirs.data.join("replays");
    std::fs::create_dir_all(&replays_dir).expect("create replays dir");
    let (views_tx, views_rx) = channel();
    let sessions = Arc::new(
        Sessions::new(&vellum_cards::CARDS, Some(replays_dir.clone()), move |u| {
            let _ = views_tx.send(u);
        })
        .with_budget(BUDGET),
    );
    sessions.enable_inspect();

    let spin_guard = fault::spin_after_first_decision();
    let start = start_game("legacy-jeskai-control", "random", 11).expect("start game");
    sessions
        .start_game(&start, None)
        .expect("launch threaded game");

    let first_update = wait_for_decision(&views_rx, Duration::from_secs(10));
    let Status::Deciding { decision } = &first_update.view.status else {
        unreachable!("wait_for_decision only returns Deciding");
    };
    let decision_id = decision.id;

    // Answer the first decision so the game thread enters `play_on` and hits the spin fault.
    sessions
        .choose(decision_id, CandidateIndex(0))
        .expect("send first answer");
    std::thread::sleep(Duration::from_millis(60));

    let service =
        ConsoleService::for_sessions(Arc::clone(&sessions), dummy_inbox(), Some(replays_dir));

    for cmd in ["board", "zone opponent hand", "stack", "pending", "check"] {
        let start_time = Instant::now();
        let reply = service.run(cmd);
        let elapsed = start_time.elapsed();
        assert!(
            reply.ok,
            "{cmd} failed while spinning: {}",
            reply.to_plain_text()
        );
        assert!(
            elapsed < Duration::from_secs(1),
            "{cmd} took {elapsed:?}, expected < 1s"
        );
        let text = reply.to_plain_text();
        assert!(
            text.contains("state at decision") && text.contains("ago"),
            "{cmd} missing decision/age header: {text}"
        );
    }

    service.close();
    drop(spin_guard);
    sessions.close();
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn inspect_panicking_save_shows_last_checkpoint() {
    let _disarm = DisarmFaults;
    let (root, dirs) = temp_dirs("panic-cp");
    let replays_dir = dirs.data.join("replays");
    let sync = SyncSession::in_dirs("legacy-jeskai-control", "random", 13, dirs)
        .expect("start sync session");
    let sessions = sync.sessions();
    let service =
        ConsoleService::for_sessions(sessions.clone(), sync.inbox(), Some(replays_dir.clone()));

    // Advance past turn 1 so at least one turn-start checkpoint exists in the replay log.
    for _ in 0..60 {
        let status = sessions.status();
        if status.turn.unwrap_or(1) >= 2 && status.open_decision.is_some() {
            break;
        }
        let reply = service.run("pass");
        if !reply.ok {
            let _ = service.run("choose 0");
        }
    }
    let replay_before = sessions.current_replay().expect("replay");
    let before_len = replay_before.log.len();
    assert!(
        replay_before
            .log
            .iter()
            .any(|e| matches!(e, vellum_session::replay::Entry::Checkpoint(_))),
        "expected a checkpoint in replay log"
    );

    let chose = service.run("choose 0");
    assert!(chose.ok, "choose 0 failed: {}", chose.to_plain_text());
    let replay_after = sessions.current_replay().expect("replay after choose");
    let bad_answer = replay_after.log[before_len].clone();
    let save_path = sessions.status().replay.expect("replay path");

    let abandon = service.run("abandon");
    assert!(abandon.ok, "abandon failed: {}", abandon.to_plain_text());
    service.close();
    sessions.close();

    // Arm the panic on `bad_answer` on the service thread, then inspect the save offline.
    let offline = ConsoleService::with_offline_save(
        vellum_client::session::SharedSessions::default(),
        dummy_inbox(),
        Some(replays_dir),
        save_path,
    );
    offline.on_service_thread(move || {
        fault::panic_on_answer(bad_answer);
    });
    let reply = offline.run("board");
    offline.on_service_thread(|| {
        fault::disarm_panic_on_answer();
    });
    assert!(reply.ok, "offline board failed: {}", reply.to_plain_text());
    let text = reply.to_plain_text();
    assert!(
        text.contains("checkpoint") && text.contains("panicked"),
        "expected checkpoint fallback note, got: {text}"
    );
    assert!(text.contains("Turn "), "{text}");

    offline.close();
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn console_inspects_objects_and_actions_from_the_same_snapshot() {
    let sync = SyncSession::new("legacy-jeskai-control", "random", 7).expect("start game");
    let service = ConsoleService::for_sessions(sync.sessions(), sync.inbox(), None);
    let found = service.run("find Island").to_plain_text();
    let id = found
        .lines()
        .find(|line| line.contains("Island [Library"))
        .and_then(|line| line.split_whitespace().next())
        .expect("an Island in a library");
    for (cmd, expected) in [("object", "printed"), ("why", "play land")] {
        let reply = service.run(&format!("{cmd} {id}"));
        let text = reply.to_plain_text();
        assert!(reply.ok, "{text}");
        assert!(
            text.starts_with("state at decision") && text.contains("ago"),
            "{text}"
        );
        assert!(text.contains("Island") && text.contains(expected), "{text}");
        assert!(text.ends_with("(shows hidden information)"), "{text}");
    }
    let by_name = service.run("object Island#2");
    assert!(
        by_name.ok && by_name.to_plain_text().contains("current"),
        "{}",
        by_name.to_plain_text()
    );
    let missing = service.run("why @65535");
    assert!(!missing.ok && missing.to_plain_text().contains("no object"));
    service.close();
}
