//! Tests for `ConsoleService`, session status, game-thread pausing, `abandon`,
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

const HANG: Duration = Duration::from_secs(120);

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

fn socket_test_dirs() -> (tempfile::TempDir, Dirs) {
    // The listener binds a Unix socket in a private subdirectory before publishing it.
    // macOS's default temporary directory can make that bind path too long.
    let root = if cfg!(unix) {
        tempfile::tempdir_in("/tmp")
    } else {
        tempfile::tempdir()
    }
    .expect("create a temporary directory for the console socket");
    let dirs = Dirs::new(root.path(), root.path().join("logs"), &Profile::default());
    (root, dirs)
}

fn dummy_inbox() -> Inbox {
    let (tx, _rx) = channel();
    Inbox::new(tx, || true)
}

fn wait_for_decision(rx: &std::sync::mpsc::Receiver<GameUpdate>) -> GameUpdate {
    let deadline = Instant::now() + HANG;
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
fn recovery_commands_require_a_library_host() {
    let (root, dirs) = temp_dirs("unsupported");
    let service = ConsoleService::new(
        SharedSessions::default(),
        dummy_inbox(),
        Some(dirs.data.join("replays")),
    );
    service.attach_frame_thread();
    for command in ["reload", "restart"] {
        let reply = service.run(command);
        assert!(!reply.ok);
        assert!(reply.to_plain_text().contains("unavailable"));
        assert!(service.poll_platform_request().is_none());
        assert!(!vellum_update::RecoveryMarker::exists(&dirs.data));
    }
    service.close();
    let _ = std::fs::remove_dir_all(root);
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

#[test]
fn hung_game_thread_status_abandon_and_resume() {
    recover_hung_game(false);
}

#[test]
fn hung_game_thread_recovers_over_console_socket() {
    recover_hung_game(true);
}

/// Exercise the same recovery directly and from an external console. The game thread
/// stays stuck until we see a new session accept a decision and publish another view.
fn recover_hung_game(over_socket: bool) {
    use vellum_client::console::socket::{ConsoleSocket, socket_dir};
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

    let first_update = wait_for_decision(&views_rx);
    assert_eq!(first_update.session, first_session);
    let Status::Deciding { decision } = &first_update.view.status else {
        unreachable!("wait_for_decision only returns Deciding");
    };
    let first_decision_id = decision.id;

    // Answer the first decision so the game thread enters `play_on` and hits the spin fault.
    sessions
        .choose(first_decision_id, CandidateIndex(0))
        .expect("send first answer");
    spin_guard.wait_until_spinning(HANG);

    let service =
        ConsoleService::for_sessions(Arc::clone(&sessions), dummy_inbox(), Some(replays_dir));
    let socket = over_socket.then(|| {
        ConsoleSocket::start_service_only(
            &socket_dir(),
            std::process::id(),
            service.handle().expect("console handle"),
        )
        .expect("start console socket")
    });
    let run = |command: &str| {
        if let Some(socket) = &socket {
            let path = socket.path().to_str().expect("console address");
            let answer = crate::live::exchange(path, &format!("run {command}"));
            return answer
                .strip_prefix("ok\n")
                .unwrap_or_else(|| panic!("{command}: {answer}"))
                .to_owned();
        }
        let reply = service.run(command);
        assert!(reply.ok, "{command}: {}", reply.to_plain_text());
        reply.to_plain_text()
    };

    let status_text = run("status");
    assert!(status_text.contains("thread: playing"), "{status_text}");

    let abandon_text = run("abandon");
    assert!(
        abandon_text.contains("restart") && abandon_text.contains("leaked"),
        "expected leaked + restart recommendation, got: {abandon_text}"
    );
    assert_eq!(sessions.status().leaked_threads, 1);
    run("resume");

    let resumed_update = wait_for_decision(&views_rx);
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
        .recv_timeout(HANG)
        .expect("resumed game should emit a view after answering");
    assert_eq!(next.session, resumed_update.session);

    drop(socket);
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
    start.humans = vec![Seat::P1];
    start.agents = StartGame::others(start.seats(), &start.humans, vellum_search::CHAMPION);
    sessions
        .start_game(&start, None)
        .expect("launch game against slow search");

    // Wait until the game emits `Status::Thinking` (the AI search has begun), answering any
    // opening human decision (such as mulligan) first if needed.
    let deadline = Instant::now() + HANG;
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
    spin_guard.wait_until_spinning(HANG);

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

#[test]
fn a_second_console_can_bind_the_same_name_only_after_close() {
    use vellum_client::console::socket::ConsoleSocket;

    let (root, _) = socket_test_dirs();
    let sessions = Arc::new(Sessions::new(&vellum_cards::CARDS, None, |_| {}));
    let service = ConsoleService::for_sessions(sessions, dummy_inbox(), None);
    let open = || {
        ConsoleSocket::start(
            root.path(),
            std::process::id(),
            service.handle().expect("console handle"),
            dummy_inbox(),
        )
    };
    let first = open().expect("the first client owns the console");
    assert!(open().is_err(), "the second client must not take its wake");
    drop(first);
    drop(open().expect("closing the first client released the name"));
}

#[test]
fn socket_rejects_oversized_lines_and_caps_connections() {
    use vellum_client::console::socket::ConsoleSocket;

    let (root, dirs) = socket_test_dirs();
    let replays_dir = dirs.data.join("replays");
    std::fs::create_dir_all(&replays_dir).expect("create replays dir");

    let sessions = Arc::new(Sessions::new(&vellum_cards::CARDS, None, |_| {}));
    let service = ConsoleService::for_sessions(sessions, dummy_inbox(), Some(replays_dir));
    let socket = ConsoleSocket::start_service_only(
        root.path(),
        std::process::id(),
        service.handle().expect("console handle"),
    )
    .expect("start console socket");
    let path = socket.path().to_str().expect("socket path");

    // Oversized line (> 64 KiB without a newline) gets an explicit error reply.
    let huge = format!("run {}", "a".repeat(70_000));
    let reply = crate::live::exchange(path, &huge);
    assert_eq!(reply, "error\nrequest line too long");

    #[cfg(unix)]
    {
        use std::os::unix::net::UnixStream;
        use vellum_client::console::socket::MAX_CONCURRENT_CONNECTIONS;

        let mut held = Vec::with_capacity(MAX_CONCURRENT_CONNECTIONS);
        for _ in 0..MAX_CONCURRENT_CONNECTIONS {
            held.push(UnixStream::connect(path).expect("hold socket connection"));
        }
        // Wait briefly for the listener thread to accept all held connections.
        let mut rejected = false;
        for _ in 0..50 {
            let answer = crate::live::exchange(path, "run status");
            if answer == "error\ntoo many concurrent console connections" {
                rejected = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(
            rejected,
            "expected connection over MAX_CONCURRENT_CONNECTIONS to be rejected"
        );
        // Dropping the idle connections frees permits for subsequent requests.
        drop(held);
        let mut recovered = false;
        for _ in 0..50 {
            let answer = crate::live::exchange(path, "run status");
            if answer.starts_with("ok\n") {
                recovered = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(
            recovered,
            "expected socket to accept requests again after idle connections close"
        );
    }

    drop(socket);
    service.close();
}

#[test]
fn terminal_edit_does_not_block_on_hung_game() {
    use vellum_client::console::socket::ConsoleSocket;

    let (root, dirs) = socket_test_dirs();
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

    // Hang the game thread before ConsoleService enables inspect snapshots.
    let spin_guard = fault::spin_after_first_decision();
    let start = start_game("legacy-jeskai-control", "random", 13).expect("start game");
    let session = sessions
        .start_game(&start, None)
        .expect("launch threaded game");

    let first_update = wait_for_decision(&views_rx);
    assert_eq!(first_update.session, session);
    let Status::Deciding { decision } = &first_update.view.status else {
        unreachable!("wait_for_decision only returns Deciding");
    };
    sessions
        .choose(decision.id, CandidateIndex(0))
        .expect("send first answer");
    spin_guard.wait_until_spinning(HANG);

    // A request that waits for the game must still be waiting when the hang guard fires.
    let service = ConsoleService::with_timeouts(
        SharedSessions::new(Arc::clone(&sessions)),
        dummy_inbox(),
        Some(replays_dir),
        HANG * 2,
        HANG,
        HANG,
    );
    let socket = ConsoleSocket::start_service_only(
        root.path(),
        std::process::id(),
        service.handle().expect("console handle"),
    )
    .expect("start console socket");
    let path = socket.path().to_str().expect("socket path");

    let (done, edited) = channel();
    let guard = std::thread::spawn(move || {
        let result = edited.recv_timeout(HANG);
        drop(spin_guard);
        result
    });
    for key in ["\"s\"", "\"t\"", "\"a\""] {
        let answer = crate::live::exchange(path, &format!("edit 1 {key}"));
        assert!(answer.starts_with("ok\n"), "edit {key} failed: {answer}");
    }
    let _ = done.send(());
    guard
        .join()
        .unwrap()
        .expect("terminal edit waited for the hung game");

    drop(socket);
    service.close();
    sessions.close();
}

/// `background list` names every registered background and the one shown, `background <name>`
/// tells the client to show it, an unknown name is refused without telling the client
/// anything, and `background auto` tells the client to show the drawn one again.
#[test]
fn background_commands_list_choose_refuse_and_restore() {
    use kit_base::table_scene::{TABLE_SCENES, TableScene};

    let (tx, rx) = channel();
    let sessions = Arc::new(Sessions::new(&vellum_cards::CARDS, None, |_| {}));
    let service = ConsoleService::for_sessions(sessions, Inbox::new(tx, || true), None);
    let chosen = || {
        rx.try_iter()
            .filter_map(|input| match input {
                app_client::Input::ChooseTableScene(scene) => Some(scene),
                _ => None,
            })
            .collect::<Vec<_>>()
    };

    let list = service.run("background list");
    assert!(list.ok, "{}", list.to_plain_text());
    let text = list.to_plain_text();
    assert!(text.contains("active: observatory"), "{text}");
    for scene in TABLE_SCENES {
        assert!(text.contains(scene.name()), "{text}");
    }

    let refused = service.run("background no-such-room");
    assert!(!refused.ok);
    assert!(refused.to_plain_text().contains("observatory"));
    assert_eq!(chosen(), Vec::<Option<TableScene>>::new());

    assert!(service.run("background observatory").ok);
    assert_eq!(chosen(), vec![Some(TableScene::OBSERVATORY)]);
    let list = service.run("background list").to_plain_text();
    assert!(list.contains("active: observatory"), "{list}");

    assert!(service.run("background auto").ok);
    assert_eq!(chosen(), vec![None]);
    service.close();
}
