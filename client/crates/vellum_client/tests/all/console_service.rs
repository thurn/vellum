//! Tests for `ConsoleService`, lock-free session status, game-thread pausing, `abandon`,
//! `resume`, and wired console commands (`status`, `threads`, `version`, `log`, `abandon`,
//! `saves`, `resume`).

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use vellum_client::console::ConsoleService;
use vellum_client::session::SharedSessions;
use vellum_client::sync::SyncSession;
use vellum_host::Inbox;
use vellum_search::Budget;
use vellum_session::protocol::Status;
use vellum_session::{CandidateIndex, GameUpdate, Seat, Sessions, StartGame, fault, start_game};
use vellum_shell::{Dirs, Profile};

fn temp_dirs(label: &str) -> (PathBuf, Dirs) {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!(
        "vellum-console-service-{}-{n}-{label}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    let dirs = Dirs::new(&root, root.join("logs"), &Profile::default());
    (root, dirs)
}

fn dummy_inbox() -> Inbox {
    let (tx, _rx) = channel();
    Inbox::new(tx, || true)
}

fn wait_for_decision(rx: &std::sync::mpsc::Receiver<GameUpdate>, timeout: Duration) -> GameUpdate {
    let deadline = Instant::now() + timeout;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        assert!(
            !remaining.is_zero(),
            "timed out waiting for a human decision view"
        );
        let update = rx
            .recv_timeout(remaining)
            .expect("session stopped before emitting a human decision");
        if matches!(update.view.status, Status::Deciding { .. }) {
            return update;
        }
    }
}

#[test]
fn sync_session_console_commands() {
    let (root, dirs) = temp_dirs("sync");
    let replays_dir = dirs.data.join("replays");
    let sync = SyncSession::in_dirs("legacy-jeskai-control", "random", 7, dirs)
        .expect("start sync session");
    let service =
        ConsoleService::for_sessions(sync.sessions(), sync.inbox(), Some(replays_dir.clone()));
    service.set_screen("game");

    let status = service.run("status");
    assert!(status.ok, "status failed: {}", status.to_plain_text());
    let status_text = status.to_plain_text();
    assert!(status_text.contains("screen: game"), "{status_text}");
    assert!(status_text.contains("thread: inline"), "{status_text}");
    assert!(status_text.contains("decision: #"), "{status_text}");
    assert!(status_text.contains("version:"), "{status_text}");

    let threads = service.run("threads");
    assert!(threads.ok, "threads failed: {}", threads.to_plain_text());
    assert!(
        threads.to_plain_text().contains("console service"),
        "{}",
        threads.to_plain_text()
    );

    let version = service.run("version");
    assert!(version.ok, "version failed: {}", version.to_plain_text());
    assert!(
        version.to_plain_text().contains("commit:"),
        "{}",
        version.to_plain_text()
    );

    let log = service.run("log 5");
    assert!(log.ok, "log failed: {}", log.to_plain_text());
    assert!(log.lines.len() <= 5);

    // Abandon flushes the writer so the save is guaranteed on disk.
    let abandon = service.run("abandon");
    assert!(abandon.ok, "abandon failed: {}", abandon.to_plain_text());
    assert!(
        abandon.to_plain_text().contains("abandoned"),
        "{}",
        abandon.to_plain_text()
    );

    let after_abandon = service.run("status");
    assert!(after_abandon.ok);
    assert!(
        after_abandon.to_plain_text().contains("game: none"),
        "{}",
        after_abandon.to_plain_text()
    );

    let saves = service.run("saves");
    assert!(saves.ok, "saves failed: {}", saves.to_plain_text());
    let saves_text = saves.to_plain_text();
    assert!(
        saves_text.contains("decisions") && saves_text.contains("gens:[0]"),
        "expected a listed save, got: {saves_text}"
    );
    let save_name = saves_text
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().next())
        .expect("save name")
        .to_owned();

    let resume = service.run("resume");
    assert!(resume.ok, "resume failed: {}", resume.to_plain_text());
    assert!(
        resume.to_plain_text().contains("resumed"),
        "{}",
        resume.to_plain_text()
    );

    let resume_named = service.run(&format!("resume {save_name}"));
    assert!(
        resume_named.ok,
        "resume named failed: {}",
        resume_named.to_plain_text()
    );

    service.close();
    let _ = std::fs::remove_dir_all(&root);
}

/// Acceptance item 3: a fault makes the game thread spin; `status` answers within 1 second,
/// and `abandon` followed by `resume` gives a playable game at its last saved decision within
/// 5 seconds.
#[test]
fn hung_game_thread_status_abandon_and_resume() {
    let (root, dirs) = temp_dirs("hung");
    let replays_dir = dirs.data.join("replays");
    std::fs::create_dir_all(&replays_dir).expect("create replays dir");
    let (views_tx, views_rx) = channel();
    let sessions = Arc::new(
        Sessions::new(&vellum_cards::CARDS, Some(replays_dir.clone()), move |u| {
            let _ = views_tx.send(u);
        })
        .with_budget(Budget {
            iterations: 32,
            trees: 1,
            parallel: false,
        }),
    );

    // Arm the spin fault so it fires after the human answers their first decision.
    let spin_guard = fault::spin_after_first_decision();
    let start = start_game("legacy-jeskai-control", "random", 11).expect("start game");
    let first_session = sessions
        .start_game(&start, None)
        .expect("launch threaded game");

    let first_update = wait_for_decision(&views_rx, Duration::from_secs(10));
    assert_eq!(first_update.session, first_session);
    let Status::Deciding { decision } = &first_update.view.status else {
        unreachable!("wait_for_decision only returns Deciding");
    };
    let first_decision_id = decision.id;

    // Answer the first decision so the game thread enters `play_on` and hits the spin fault.
    sessions
        .choose(first_decision_id, CandidateIndex(0))
        .expect("send first answer");
    // Give the game thread a moment to enter the spin fault.
    std::thread::sleep(Duration::from_millis(50));

    let service =
        ConsoleService::for_sessions(Arc::clone(&sessions), dummy_inbox(), Some(replays_dir));

    // 1. `status` must answer within 1 second without blocking on the spinning game thread.
    let status_start = Instant::now();
    let status = service.run("status");
    let status_elapsed = status_start.elapsed();
    assert!(status.ok, "status failed: {}", status.to_plain_text());
    assert!(
        status_elapsed < Duration::from_secs(1),
        "status took {status_elapsed:?}, expected < 1s"
    );
    let status_text = status.to_plain_text();
    assert!(status_text.contains("thread: playing"), "{status_text}");

    // 2. `abandon` followed by `resume` must give a playable game within 5 seconds.
    let recover_start = Instant::now();
    let abandon = service.run("abandon");
    assert!(abandon.ok, "abandon failed: {}", abandon.to_plain_text());
    let abandon_text = abandon.to_plain_text();
    assert!(
        abandon_text.contains("restart") && abandon_text.contains("leaked"),
        "expected leaked + restart recommendation, got: {abandon_text}"
    );
    assert_eq!(sessions.status().leaked_threads, 1);

    let resume = service.run("resume");
    assert!(resume.ok, "resume failed: {}", resume.to_plain_text());

    let resumed_update = wait_for_decision(&views_rx, Duration::from_secs(3));
    let recover_elapsed = recover_start.elapsed();
    assert!(
        recover_elapsed < Duration::from_secs(5),
        "abandon + resume took {recover_elapsed:?}, expected < 5s"
    );
    assert_ne!(resumed_update.session, first_session);
    let Status::Deciding { decision } = &resumed_update.view.status else {
        unreachable!("wait_for_decision only returns Deciding");
    };
    // Verify the resumed game is playable by answering its open decision and receiving another view.
    let resumed_decision_id = decision.id;
    sessions
        .choose(resumed_decision_id, CandidateIndex(0))
        .expect("answer resumed decision");
    let next = views_rx
        .recv_timeout(Duration::from_secs(5))
        .expect("resumed game should emit a view after answering");
    assert_eq!(next.session, resumed_update.session);

    service.close();
    sessions.close();
    // Release the detached spinning thread so it exits cleanly before the test returns.
    drop(spin_guard);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn search_interrupted_by_abandon_plays_no_move() {
    let (root, dirs) = temp_dirs("search-stop");
    let replays_dir = dirs.data.join("replays");
    std::fs::create_dir_all(&replays_dir).expect("create replays dir");
    let (views_tx, views_rx) = channel();
    let agent_moves = Arc::new(AtomicUsize::new(0));
    let moves_counter = Arc::clone(&agent_moves);
    let sessions = Arc::new(
        Sessions::new(&vellum_cards::CARDS, Some(replays_dir.clone()), move |u| {
            let _ = views_tx.send(u);
        })
        .with_moves(move |_session, _m| {
            moves_counter.fetch_add(1, Ordering::SeqCst);
        })
        .with_budget(Budget {
            iterations: 500_000,
            trees: 1,
            parallel: false,
        }),
    );

    // Seat the human in P1 so the AI (P0) searches on its opening decision/turn.
    let mut start =
        start_game("legacy-jeskai-control", vellum_search::CHAMPION, 19).expect("start game");
    start.human = Some(Seat::P1);
    start.agents = StartGame::others(start.seats(), start.human, vellum_search::CHAMPION);
    sessions
        .start_game(&start, None)
        .expect("launch game against slow search");

    // Wait until the game emits `Status::Thinking` (the AI search has begun), answering any
    // opening human decision (such as mulligan) first if needed.
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        assert!(!remaining.is_zero(), "timed out waiting for AI search");
        let update = views_rx
            .recv_timeout(remaining)
            .expect("session stopped before AI search");
        match &update.view.status {
            Status::Thinking => break,
            Status::Deciding { decision } => {
                sessions
                    .choose(decision.id, CandidateIndex(0))
                    .expect("answer opening human decision");
            }
            _ => {}
        }
    }

    let moves_before = agent_moves.load(Ordering::SeqCst);
    let service =
        ConsoleService::for_sessions(Arc::clone(&sessions), dummy_inbox(), Some(replays_dir));
    let abandon = service.run("abandon");
    assert!(abandon.ok, "abandon failed: {}", abandon.to_plain_text());
    assert!(
        abandon.to_plain_text().contains("game thread stopped"),
        "search should stop cleanly via vellum_search::stop, got: {}",
        abandon.to_plain_text()
    );
    assert_eq!(sessions.status().leaked_threads, 0);
    assert_eq!(
        agent_moves.load(Ordering::SeqCst),
        moves_before,
        "an interrupted search must play no move"
    );

    service.close();
    sessions.close();
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn pause_timeout_and_client_timeout_suggest_next_command() {
    let (root, dirs) = temp_dirs("timeouts");
    let (views_tx, views_rx) = channel();
    let sessions = Arc::new(Sessions::new(&vellum_cards::CARDS, None, move |u| {
        let _ = views_tx.send(u);
    }));
    let spin_guard = fault::spin_on_next_step();
    let start = start_game("legacy-jeskai-control", "random", 23).expect("start game");
    sessions.start_game(&start, None).expect("start game");
    std::thread::sleep(Duration::from_millis(50));

    let service = ConsoleService::with_timeouts(
        SharedSessions::new(Arc::clone(&sessions)),
        dummy_inbox(),
        Some(dirs.data.join("replays")),
        Duration::from_millis(100),
        Duration::from_millis(100),
        Duration::from_millis(100),
    );
    service.attach_frame_thread();

    // Game pause timeout suggests `abandon`.
    let pause_err = service
        .with_game_or_save(|_| ())
        .expect_err("spinning game should time out");
    assert!(!pause_err.ok);
    assert!(
        pause_err.to_plain_text().contains("abandon"),
        "{}",
        pause_err.to_plain_text()
    );

    // Unpolled frame thread times out on `Client` commands (`ui reset`).
    let client_err = service.run("ui reset");
    assert!(!client_err.ok);
    assert!(
        client_err.to_plain_text().contains("did not answer"),
        "{}",
        client_err.to_plain_text()
    );

    let _ = service.run("abandon");
    service.close();
    sessions.close();
    drop(views_rx);
    drop(spin_guard);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn offline_save_mode_runs_game_closure_and_writes_back() {
    let (root, dirs) = temp_dirs("offline");
    let replays_dir = dirs.data.join("replays");
    let sync = SyncSession::in_dirs("legacy-jeskai-control", "random", 29, dirs)
        .expect("start sync session");
    let sessions = sync.sessions();
    let _ = sessions.abandon(Duration::from_secs(1));
    let saves = vellum_session::list_saves(&replays_dir);
    assert_eq!(saves.len(), 1, "expected one saved game");
    let save_path = saves[0].path.clone();

    let service = ConsoleService::with_offline_save(
        SharedSessions::new(sessions),
        dummy_inbox(),
        Some(replays_dir),
        save_path.clone(),
    );
    let log_len = service
        .with_game_or_save(|game| game.replay().log.len())
        .expect("offline save should load and run");
    assert!(save_path.is_file());
    let reloaded = vellum_session::ReplayFile::load(&save_path, &vellum_cards::CARDS)
        .expect("written save must still load");
    assert_eq!(reloaded.log.len(), log_len);

    service.close();
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn safe_mode_on_persists_across_client_restart() {
    let (root, dirs) = temp_dirs("safe_mode");
    let replays_dir = dirs.data.join("replays");
    std::fs::create_dir_all(&replays_dir).expect("create replays dir");

    let sessions = Arc::new(Sessions::new(&vellum_cards::CARDS, None, |_| {}));
    let service = ConsoleService::for_sessions(sessions, dummy_inbox(), Some(replays_dir));
    let reply = service.run("safe-mode on");
    assert!(reply.ok, "{}", reply.to_plain_text());
    service.close();

    // Simulate a client restart by reopening settings from the same data folder and handing them
    // to a fresh Client.
    let (loaded, saver) = vellum_client::settings::Saver::open(dirs.data.clone(), |err| {
        panic!("settings error: {err}");
    });
    let settings = loaded
        .settings
        .expect("safe-mode on must persist settings.json");
    assert!(settings.safe_mode, "safe_mode must be persisted as true");

    let mut client = app_client::Client::new(crate::test_data::data(), app_client::Config::LARGEST);
    client.handle(app_client::Input::Settings(settings));
    assert_eq!(
        client.graphics_setting(),
        app_client::settings::Graphics::Baseline
    );
    assert_eq!(client.tier(), kit_ui::input::Tier::Baseline);

    drop(saver);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn report_command_writes_console_txt() {
    let (root, dirs) = temp_dirs("report");
    let replays_dir = dirs.data.join("replays");
    let bugs_dir = dirs.data.join("bugs");
    std::fs::create_dir_all(&replays_dir).expect("create replays dir");

    let sessions = Arc::new(Sessions::new(&vellum_cards::CARDS, None, |_| {}));
    let service = ConsoleService::for_sessions(sessions, dummy_inbox(), Some(replays_dir));
    let status_reply = service.run("status");
    assert!(status_reply.ok);
    let reply = service.run("report test bug from console");
    assert!(reply.ok, "{}", reply.to_plain_text());
    service.close();

    let mut found_console_txt = None;
    for entry in std::fs::read_dir(&bugs_dir)
        .expect("read bugs dir")
        .flatten()
    {
        let candidate = entry.path().join("console.txt");
        if candidate.is_file() {
            found_console_txt =
                Some(std::fs::read_to_string(&candidate).expect("read console.txt"));
            break;
        }
    }
    let contents = found_console_txt.expect("report must write console.txt in the bug folder");
    assert!(
        contents.contains("> status"),
        "console.txt should include prior commands: {contents}"
    );
    assert!(
        contents.contains("> report test bug from console"),
        "console.txt should include the report command: {contents}"
    );

    let _ = std::fs::remove_dir_all(&root);
}

/// Epic acceptance item 3 over the console socket: a fault makes the game thread spin; over the
/// socket `status` answers within 1 second, and `abandon` followed by `resume` gives a playable
/// game within 5 seconds. Also verifies mode 0600 on Unix.
#[cfg(any(unix, windows))]
#[test]
fn hung_game_thread_recovers_over_console_socket() {
    use vellum_client::console::socket::ConsoleSocket;

    let (root, dirs) = temp_dirs("hung-socket");
    let replays_dir = dirs.data.join("replays");
    std::fs::create_dir_all(&replays_dir).expect("create replays dir");
    let (views_tx, views_rx) = channel();
    let sessions = Arc::new(
        Sessions::new(&vellum_cards::CARDS, Some(replays_dir.clone()), move |u| {
            let _ = views_tx.send(u);
        })
        .with_budget(Budget {
            iterations: 32,
            trees: 1,
            parallel: false,
        }),
    );

    let spin_guard = fault::spin_after_first_decision();
    let start = start_game("legacy-jeskai-control", "random", 17).expect("start game");
    let first_session = sessions
        .start_game(&start, None)
        .expect("launch threaded game");

    let first_update = wait_for_decision(&views_rx, Duration::from_secs(10));
    assert_eq!(first_update.session, first_session);
    let Status::Deciding { decision } = &first_update.view.status else {
        unreachable!("wait_for_decision only returns Deciding");
    };
    sessions
        .choose(decision.id, CandidateIndex(0))
        .expect("send first answer");
    std::thread::sleep(Duration::from_millis(50));

    let service =
        ConsoleService::for_sessions(Arc::clone(&sessions), dummy_inbox(), Some(replays_dir));
    // Short path so Unix sockaddr_un stays well under 104 bytes.
    let sock_dir = if cfg!(windows) {
        std::env::temp_dir()
    } else {
        PathBuf::from("/tmp")
    }
    .join(format!("vellum-sock-acc3-{}", std::process::id()));
    std::fs::create_dir_all(&sock_dir).expect("create socket dir");
    let socket = ConsoleSocket::start_service_only(
        &sock_dir,
        std::process::id(),
        service.handle().expect("console handle"),
    )
    .expect("start console socket");
    let sock_path = socket.path().display().to_string();

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(socket.path())
            .expect("socket metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "socket mode must be 0600, got {mode:o}");
    }

    // 1. `status` over the socket answers within 1 second while the game thread spins.
    let status_start = Instant::now();
    let status_raw = crate::live::exchange(&sock_path, "run status");
    let status_elapsed = status_start.elapsed();
    let (status_head, status_body) = status_raw.split_once('\n').unwrap_or((&status_raw, ""));
    assert_eq!(status_head, "ok", "{status_body}");
    assert!(
        status_elapsed < Duration::from_secs(1),
        "status over socket took {status_elapsed:?}, expected < 1s"
    );
    assert!(status_body.contains("thread: playing"), "{status_body}");

    // 2. `abandon` followed by `resume` over the socket gives a playable game within 5 seconds.
    let recover_start = Instant::now();
    let abandon_raw = crate::live::exchange(&sock_path, "run abandon");
    let (abandon_head, abandon_body) = abandon_raw.split_once('\n').unwrap_or((&abandon_raw, ""));
    assert_eq!(abandon_head, "ok", "{abandon_body}");
    assert!(
        abandon_body.contains("restart") && abandon_body.contains("leaked"),
        "expected leaked + restart recommendation, got: {abandon_body}"
    );

    let resume_raw = crate::live::exchange(&sock_path, "run resume");
    let (resume_head, resume_body) = resume_raw.split_once('\n').unwrap_or((&resume_raw, ""));
    assert_eq!(resume_head, "ok", "{resume_body}");

    let resumed_update = wait_for_decision(&views_rx, Duration::from_secs(3));
    let recover_elapsed = recover_start.elapsed();
    assert!(
        recover_elapsed < Duration::from_secs(5),
        "abandon + resume over socket took {recover_elapsed:?}, expected < 5s"
    );
    assert_ne!(resumed_update.session, first_session);
    let Status::Deciding { decision } = &resumed_update.view.status else {
        unreachable!("wait_for_decision only returns Deciding");
    };
    sessions
        .choose(decision.id, CandidateIndex(0))
        .expect("answer resumed decision");
    let next = views_rx
        .recv_timeout(Duration::from_secs(5))
        .expect("resumed game should emit a view after answering");
    assert_eq!(next.session, resumed_update.session);

    drop(socket);
    assert!(!std::path::Path::new(&sock_path).exists());
    service.close();
    sessions.close();
    drop(spin_guard);
    let _ = std::fs::remove_dir_all(&sock_dir);
    let _ = std::fs::remove_dir_all(&root);
}
