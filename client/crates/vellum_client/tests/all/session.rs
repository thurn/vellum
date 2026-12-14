//! The frame thread never waits for the session: while the session thread is inside a call
//! that does not return until the test lets it, the frame loop draws a frame on every tick and
//! the commands sent meanwhile queue up. Each reply then reaches the host's inbox, in order.
//! And what `--agent` reports of the opponent's searches.

use kit_ui::input::Input as DeviceInput;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use app_client::Input;
use app_client::command::{Reply, SessionCommand};
use app_client::{Client, Config};
use kit_frame::frame::Frame;
use kit_ui::input::Lifecycle;
use vellum_client::session::{self, Session};
use vellum_host::{Class, Draw, FrameLoop, Inbox, Shown, Ticks};
use vellum_protocol::StartRequest;
use vellum_session::{SessionError, SessionId};

mod calibration;

/// A stand-in for `Sessions` whose every call takes as long as the test holds it: it returns
/// only when the test sends it a release.
struct Held {
    releases: Receiver<()>,
}

impl Session for Held {
    /// Answers each concession with an error that names its session, so that the test can
    /// tell the replies apart, and a start (which judges a fair deal for seconds) with success.
    fn run(&mut self, command: SessionCommand) -> Reply {
        self.releases.recv().expect("the test releases every call");
        match command {
            SessionCommand::Concede(session) => {
                Reply::Done(Err(SessionError::StaleSession { session }))
            }
            SessionCommand::Start(_) => Reply::Started(Ok(())),
            _ => panic!("the test sends only concessions and starts"),
        }
    }
}

#[test]
fn closing_with_zero_wait_returns_while_a_session_command_is_blocked() {
    struct Blocked {
        entered: std::sync::mpsc::Sender<()>,
        release: Receiver<()>,
    }
    impl Session for Blocked {
        fn run(&mut self, _: SessionCommand) -> Reply {
            self.entered.send(()).unwrap();
            let _ = self.release.recv();
            Reply::Done(Ok(()))
        }
    }

    let (entered, running) = channel();
    let (release, blocked) = channel();
    let (sender, _inbox) = channel();
    let mut blocked = Some(blocked);
    let commands = session::spawn(
        Class::Utility,
        move || Blocked {
            entered: entered.clone(),
            release: blocked.take().unwrap(),
        },
        Inbox::new(sender, || true),
    );
    commands.send(SessionCommand::Concede(SessionId(1)));
    running.recv().unwrap();
    commands.close_within(Duration::ZERO);
    release.send(()).unwrap();
}

#[test]
fn closing_joins_a_finished_session_without_waiting_for_the_deadline() {
    struct Ending(std::sync::mpsc::Sender<()>);
    impl Session for Ending {
        fn run(&mut self, _: SessionCommand) -> Reply {
            Reply::Done(Ok(()))
        }
        fn end(&mut self) {
            self.0.send(()).unwrap();
        }
    }
    let (ended, end_signal) = channel();
    let (sender, _inbox) = channel();
    let commands = session::spawn(
        Class::Utility,
        move || Ending(ended.clone()),
        Inbox::new(sender, || true),
    );
    let (closed, close_signal) = channel();
    let thread = std::thread::spawn(move || {
        commands.close_within(Duration::from_secs(60));
        closed.send(()).unwrap();
    });
    close_signal
        .recv_timeout(Duration::from_secs(10))
        .expect("closing returns when the session ends");
    end_signal
        .try_recv()
        .expect("the session ended before close returned");
    thread.join().unwrap();
}

struct NoTicks;

impl Ticks for NoTicks {
    fn set_running(&mut self, _running: bool) {}
}

struct Counter(u32);

impl Draw for Counter {
    fn draw(&mut self, _frame: &Frame) -> Option<Shown> {
        self.0 += 1;
        Some(Shown::default())
    }
}

#[test]
fn the_frame_loop_draws_every_tick_while_the_session_is_busy() {
    let (releases, held) = channel();
    let (sender, inbox) = channel();
    let mut held = Some(held);
    let commands = session::spawn(
        Class::Utility,
        move || Held {
            releases: held.take().expect("built once"),
        },
        Inbox::new(sender, || true),
    );
    let client = Client::new(
        crate::test_data::data(),
        Config {
            elements: 64,
            draws: 64,
            name_bytes: 1024,
        },
    );
    let mut frames = FrameLoop::new(client, NoTicks);
    let mut counter = Counter(0);
    let mut sent = 0;
    for tick in 0..30_u32 {
        if tick % 5 == 0 {
            commands.send(SessionCommand::Concede(SessionId(sent)));
            sent += 1;
        }
        // Any input makes the client want the next frame.
        frames.handle(Input::Device(DeviceInput::Lifecycle(Lifecycle::Resumed)));
        let drawn = frames.tick(u64::from(tick + 1) * 8_333_333, &mut counter);
        assert!(drawn.is_some(), "tick {tick} drew no frame");
    }
    assert_eq!(counter.0, 30);
    assert!(inbox.try_recv().is_err(), "a held call answered");
    for _ in 0..sent {
        releases.send(()).expect("the session thread runs");
    }
    for id in 0..sent {
        let reply = inbox.recv().expect("a reply for every command");
        let Input::Reply(Reply::Done(Err(SessionError::StaleSession { session }))) = reply else {
            panic!("not the stand-in's reply: {reply:?}");
        };
        assert_eq!(session, SessionId(id), "the replies came out of order");
    }
    commands.close();
}

#[test]
fn a_fair_start_judged_on_the_session_thread_leaves_the_frame_loop_drawing() {
    let (releases, held) = channel();
    let (sender, inbox) = channel();
    let mut held = Some(held);
    let commands = session::spawn(
        Class::Utility,
        move || Held {
            releases: held.take().expect("built once"),
        },
        Inbox::new(sender, || true),
    );
    let client = Client::new(
        crate::test_data::data(),
        Config {
            elements: 64,
            draws: 64,
            name_bytes: 1024,
        },
    );
    let mut frames = FrameLoop::new(client, NoTicks);
    let mut counter = Counter(0);
    commands.send(SessionCommand::Start(StartRequest {
        format: None,
        opponents: None,
        agent: "random".to_owned(),
        seed: None,
        fair: true,
        deck: vellum_protocol::RANDOM_DECK.to_owned(),
        opponent_deck: None,
        work: None,
    }));
    for tick in 0..30_u32 {
        frames.handle(Input::Device(DeviceInput::Lifecycle(Lifecycle::Resumed)));
        let drawn = frames.tick(u64::from(tick + 1) * 8_333_333, &mut counter);
        assert!(
            drawn.is_some(),
            "tick {tick} drew no frame while the deal was judged"
        );
    }
    assert_eq!(counter.0, 30);
    assert!(inbox.try_recv().is_err(), "the held start answered");
    releases.send(()).expect("the session thread runs");
    let reply = inbox.recv().expect("a reply to the start");
    assert!(
        matches!(reply, Input::Reply(Reply::Started(Ok(())))),
        "{reply:?}"
    );
    commands.close();
}

#[test]
fn the_search_report_rates_rollouts_and_engine_steps_over_the_time_searched() {
    let searches = [
        session::Searched {
            ms: 1_500,
            rollouts: 3_000,
            work: 1_000_000,
        },
        session::Searched {
            ms: 500,
            rollouts: 1_000,
            work: 3_000_000,
        },
    ];
    assert_eq!(
        session::search_report(&searches).as_deref(),
        Some(
            "vellum: search: 2 decisions searched in 2.0 s, 4000 rollouts and 4000000 engine \
             steps: 2000 rollouts/s, 2000000 engine steps/s"
        )
    );
    assert_eq!(session::search_report(&[]), None);
}

fn run_stopped_write_case(
    scratch: &std::path::Path,
    name: &str,
    setup: &dyn Fn(&std::path::Path),
    expected_notice: Option<(app_client::Failure, &str)>,
) {
    use app_client::{Client, Config, Failure};
    use kit_frame::frame::Role;
    use kit_ui::input::{Input as DeviceInput, Insets, Size};
    use vellum_client::session::Session as _;

    let data = scratch.join(name);
    std::fs::create_dir_all(&data).unwrap();
    setup(&data);
    let dirs = vellum_shell::Dirs {
        data: data.clone(),
        logs: data.join("logs"),
        bugs: data.join("bugs"),
    };

    let mut client = Client::new(crate::test_data::data(), Config::LARGEST);
    client.handle(Input::Device(DeviceInput::Surface {
        size: Size {
            width: 1600.0,
            height: 900.0,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    }));

    let loaded = vellum_client::settings::load(&dirs.data);
    if let Some(settings) = loaded.settings {
        client.handle(Input::Settings(settings));
    }
    if loaded.problem.is_some() && !dirs.data.join(vellum_client::settings::BACKUP).is_file() {
        client.handle(Input::Failure(Failure::SettingsReset));
    }

    let (sender, inbox) = channel();
    let mut live = session::Live::new(Some(dirs), Inbox::new(sender, || true));
    live.begin();
    for input in inbox.try_iter() {
        if let Some((expected_failure, _)) = expected_notice
            && let Input::Failure(failure) = &input
        {
            assert_eq!(*failure, expected_failure, "{name}");
        }
        client.handle(input);
    }
    live.end();

    let frame = client.frame(2_000_000_000);
    let has_notice = frame.resolved.iter().any(|element| {
        element.role == Role::Region && frame.name(element.name) == "failure notice"
    });
    match expected_notice {
        Some((_, words)) => {
            assert!(has_notice, "{name}: missing failure notice on start screen");
            assert!(
                frame
                    .resolved
                    .iter()
                    .any(|element| frame.name(element.name) == words),
                "{name}: missing notice words {words:?}"
            );
        }
        None => assert!(!has_notice, "{name}: unexpected failure notice"),
    }
}

#[test]
fn live_begin_on_stopped_write_states_reaches_start_screen_with_notice() {
    use app_client::Failure;

    let scratch = tempfile::tempdir().unwrap();
    let run_case =
        |name, setup, expected| run_stopped_write_case(scratch.path(), name, setup, expected);

    run_case(
        "truncated-replay",
        &|data| {
            let replays = data.join("replays");
            std::fs::create_dir_all(&replays).unwrap();
            std::fs::write(replays.join("1000-1.json"), b"{\"formatVersion\":1").unwrap();
        },
        Some((
            Failure::SaveNotRestored,
            "A saved game could not be restored.",
        )),
    );
    assert!(
        scratch
            .path()
            .join("truncated-replay/replays/unreadable/1000-1.json")
            .is_file()
    );

    run_case(
        "empty-replay",
        &|data| {
            let replays = data.join("replays");
            std::fs::create_dir_all(&replays).unwrap();
            std::fs::write(replays.join("1000-1.json"), b"").unwrap();
        },
        Some((
            Failure::SaveNotRestored,
            "A saved game could not be restored.",
        )),
    );
    assert!(
        scratch
            .path()
            .join("empty-replay/replays/unreadable/1000-1.json")
            .is_file()
    );

    run_case(
        "only-partial-replay",
        &|data| {
            let replays = data.join("replays");
            std::fs::create_dir_all(&replays).unwrap();
            std::fs::write(replays.join("1000-1.partial"), b"{\"formatVersion\":1").unwrap();
        },
        None,
    );
    assert!(
        scratch
            .path()
            .join("only-partial-replay/replays/1000-1.partial")
            .is_file()
    );

    run_case(
        "truncated-settings",
        &|data| {
            std::fs::write(data.join(vellum_client::settings::FILE), b"{\"version\":2").unwrap();
        },
        Some((Failure::SettingsReset, "Settings were reset.")),
    );
    assert!(
        scratch
            .path()
            .join("truncated-settings")
            .join(vellum_client::settings::UNREADABLE)
            .is_file()
    );
}

#[test]
fn a_session_thread_panic_notifies_the_client_and_rebuilds_the_session() {
    use app_client::Failure;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use vellum_session::journal::{self, Level};

    struct PanicOnce {
        generation: usize,
        begins: Arc<AtomicUsize>,
    }

    impl Session for PanicOnce {
        fn begin(&mut self) {
            self.begins.fetch_add(1, Ordering::SeqCst);
        }

        fn run(&mut self, command: SessionCommand) -> Reply {
            assert!(self.generation > 0, "a test fault: session run panicked");
            match command {
                SessionCommand::Concede(session) => {
                    Reply::Done(Err(SessionError::StaleSession { session }))
                }
                _ => Reply::Done(Ok(())),
            }
        }
    }

    let begins = Arc::new(AtomicUsize::new(0));
    let built = Arc::new(AtomicUsize::new(0));
    let (sender, inbox) = channel();
    let commands = session::spawn(
        Class::Utility,
        {
            let begins = Arc::clone(&begins);
            let built = Arc::clone(&built);
            move || {
                let generation = built.fetch_add(1, Ordering::SeqCst);
                PanicOnce {
                    generation,
                    begins: Arc::clone(&begins),
                }
            }
        },
        Inbox::new(sender, || true),
    );

    commands.send(SessionCommand::Concede(SessionId(1)));
    let notice = inbox.recv().expect("the panic notifies the client");
    assert_eq!(notice, Input::Failure(Failure::GameStopped));

    commands.send(SessionCommand::Concede(SessionId(2)));
    let reply = inbox.recv().expect("the rebuilt session answers");
    assert_eq!(
        reply,
        Input::Reply(Reply::Done(Err(SessionError::StaleSession {
            session: SessionId(2),
        })))
    );

    commands.close();
    assert_eq!(built.load(Ordering::SeqCst), 2, "rebuilt once");
    assert_eq!(
        begins.load(Ordering::SeqCst),
        1,
        "begin is not called on the rebuilt session"
    );
    assert!(
        journal::recent(journal::CAPACITY).iter().any(|record| {
            record.level == Level::Error
                && record.source == "session"
                && record.data["step"] == "run"
                && record.data["panic"]
                    .as_str()
                    .is_some_and(|text| text.contains("session run panicked"))
        }),
        "the journal holds the session panic"
    );
}

fn make_unfinished_save(dirs: &vellum_shell::Dirs) -> std::path::PathBuf {
    let (sent, views) = channel();
    let sessions = vellum_shell::sessions(&vellum_cards::CARDS, dirs, move |view| {
        sent.send(view).unwrap();
    });
    sessions
        .start(&StartRequest {
            format: None,
            opponents: None,
            agent: "random".to_owned(),
            seed: Some(42),
            fair: false,
            deck: vellum_protocol::RANDOM_DECK.to_owned(),
            opponent_deck: None,
            work: None,
        })
        .unwrap();
    loop {
        let view = views.recv().expect("the unfinished game sends a view");
        if matches!(view.view.status, vellum_session::Status::Deciding { .. }) {
            break;
        }
    }
    drop(sessions);
    let replays = dirs.data.join("replays");
    let saved = std::fs::read_dir(&replays)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let held = dirs.data.join("older.json");
    std::fs::rename(saved, &held).unwrap();
    held
}

#[test]
fn launch_moves_bad_save_aside_notifies_and_resumes_older_game() {
    use app_client::Failure;
    use kit_frame::frame::Role;
    use kit_ui::input::{Insets, Size};

    let scratch = tempfile::tempdir().unwrap();
    let data = scratch.path();
    let dirs = vellum_shell::Dirs {
        data: data.to_owned(),
        logs: data.join("logs"),
        bugs: data.join("bugs"),
    };
    let held = make_unfinished_save(&dirs);
    let replays = data.join("replays");
    let older = replays.join("1000-1.json");
    let bad = replays.join("9999999999999-1.json");
    std::fs::write(&bad, b"{broken").unwrap();

    let (sender, inbox) = channel();
    let mut live = session::Live::new(Some(dirs.clone()), Inbox::new(sender, || true));
    let mut client = Client::new(crate::test_data::data(), Config::LARGEST);
    client.handle(Input::Device(DeviceInput::Surface {
        size: Size {
            width: 1600.0,
            height: 900.0,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    }));
    live.begin();
    let mut saw_agents = false;
    loop {
        let input = inbox
            .recv()
            .expect("the live session sends its launch inputs");
        match &input {
            Input::Agents(_) => saw_agents = true,
            Input::Failure(Failure::SaveNotRestored) => {
                assert!(saw_agents, "the notice follows the start screen");
                client.handle(input);
                break;
            }
            _ => {}
        }
        client.handle(input);
    }
    let frame = client.frame(2_000_000_000);
    assert!(!frame.menu_faces.is_empty());
    assert!(
        frame
            .resolved
            .iter()
            .any(|element| element.role == Role::Button
                && frame.name(element.name) == "Single Player")
    );
    assert!(frame.resolved.iter().any(
        |element| element.role == Role::Region && frame.name(element.name) == "failure notice"
    ));
    assert!(
        frame
            .resolved
            .iter()
            .any(|element| frame.name(element.name) == "A saved game could not be restored.")
    );
    assert!(replays.join("unreadable/9999999999999-1.json").is_file());

    // A second damaged save is skipped when the player asks to resume the older game.
    std::fs::rename(held, &older).unwrap();
    let second_bad = replays.join("9999999999998-1.json");
    std::fs::write(&second_bad, b"{broken again").unwrap();
    assert!(matches!(
        live.run(SessionCommand::Resume),
        Reply::Done(Ok(()))
    ));
    let mut saw_notice = false;
    let mut resumed = false;
    while !(saw_notice && resumed) {
        let input = inbox
            .recv()
            .expect("the live session sends its resume inputs");
        match &input {
            Input::Failure(Failure::SaveNotRestored) => saw_notice = true,
            Input::GameStarted {
                game,
                resumed: true,
                ..
            } => {
                assert_eq!(game.as_deref(), Some("1000-1"));
                resumed = true;
            }
            _ => {}
        }
        client.handle(input);
    }
    assert!(replays.join("unreadable/9999999999998-1.json").is_file());
    assert!(older.is_file());
    live.end();
    drop(live);

    assert_launch_resumes_older(dirs, &replays, &bad);
}

fn assert_launch_resumes_older(
    dirs: vellum_shell::Dirs,
    replays: &std::path::Path,
    bad: &std::path::Path,
) {
    use app_client::Failure;
    // At launch, a damaged newer save also leaves the older game available to resume.
    std::fs::write(bad, b"{broken on launch").unwrap();
    let (sender, inbox) = channel();
    let (calibrated, calls) = channel::<()>();
    let mut live = session::Live::new(Some(dirs), Inbox::new(sender, || true)).calibrating(
        None,
        None,
        Box::new(move || {
            calibrated.send(()).unwrap();
            None
        }),
    );
    live.begin();
    live.start_screen_ready();
    assert_eq!(calls.recv(), Err(std::sync::mpsc::RecvError));
    let (mut agents, mut notice, mut resumed) = (false, false, false);
    while !(notice && resumed) {
        match inbox
            .recv()
            .expect("the live session sends its launch inputs")
        {
            Input::Agents(_) => agents = true,
            Input::Failure(Failure::SaveNotRestored) => {
                assert!(agents, "the notice follows the agents");
                notice = true;
            }
            Input::GameStarted {
                game,
                resumed: true,
                ..
            } => {
                assert_eq!(game.as_deref(), Some("1000-1"));
                resumed = true;
            }
            _ => {}
        }
    }
    assert!(replays.join("unreadable/9999999999999-1.json").is_file());
    live.end();
}

#[test]
fn after_a_quit_launch_offers_continue_which_enter_resumes() {
    use kit_frame::frame::Role;
    use kit_ui::input::{Insets, Key, KeyCode, KeyPhase, Modifiers, Size};

    let scratch = tempfile::tempdir().unwrap();
    let data = scratch.path();
    let dirs = vellum_shell::Dirs {
        data: data.to_owned(),
        logs: data.join("logs"),
        bugs: data.join("bugs"),
    };
    let held = make_unfinished_save(&dirs);
    std::fs::rename(held, data.join("replays/1000-1.json")).unwrap();
    std::fs::write(dirs.quit_marker(), b"").unwrap();

    let (sender, inbox) = channel();
    let mut live = session::Live::new(Some(dirs.clone()), Inbox::new(sender, || true));
    let mut client = Client::new(crate::test_data::data(), Config::LARGEST);
    client.handle(Input::Device(DeviceInput::Surface {
        size: Size {
            width: 1600.0,
            height: 900.0,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    }));
    live.begin();
    let mut offered = false;
    loop {
        let input = inbox
            .recv()
            .expect("the live session sends its launch inputs");
        match &input {
            Input::SavedGame => offered = true,
            Input::GameStarted { .. } => panic!("a launch after a quit resumes nothing"),
            _ => {}
        }
        let agents = matches!(input, Input::Agents(_));
        client.handle(input);
        if agents {
            break;
        }
    }
    assert!(offered, "the saved game is offered before the start screen");

    // Continue is the main menu's first button, focused with its ring shown.
    client.frame(1_000_000_000);
    let frame = client.frame(2_000_000_000);
    let buttons: Vec<&str> = (frame.resolved.iter())
        .filter(|element| element.role == Role::Button)
        .map(|element| frame.name(element.name))
        .filter(|name| ["Continue", "Single Player"].contains(name))
        .collect();
    assert_eq!(buttons, ["Continue", "Single Player"]);
    assert!(client.focus_shown(), "the focus ring shows");

    for phase in [KeyPhase::Down, KeyPhase::Up] {
        client.handle(Input::Device(DeviceInput::Key(Key {
            code: KeyCode::Enter,
            phase,
            modifiers: Modifiers::default(),
        })));
    }
    let command = std::iter::from_fn(|| client.next_command())
        .find(|command| matches!(command, SessionCommand::Resume))
        .expect("Enter on Continue resumes the saved game");
    assert!(matches!(live.run(command), Reply::Done(Ok(()))));
    loop {
        let input = inbox.recv().expect("the resumed game starts");
        if let Input::GameStarted { game, resumed, .. } = &input {
            assert_eq!((game.as_deref(), *resumed), (Some("1000-1"), true));
            break;
        }
    }
    assert!(
        !dirs.quit_marker().exists(),
        "the next launch resumes the game it is in"
    );
    live.end();
}

#[test]
fn repeated_panic_at_same_decision_writes_recovery_marker() {
    struct PanicAtDecision {
        data_dir: std::path::PathBuf,
    }

    impl Session for PanicAtDecision {
        fn panic_point(&self) -> Option<(String, usize)> {
            Some(("game-1".to_owned(), 7))
        }

        fn recovery_data_dir(&self) -> Option<&std::path::Path> {
            Some(&self.data_dir)
        }

        fn run(&mut self, _command: SessionCommand) -> Reply {
            panic!("deterministic test panic at decision 7");
        }
    }

    let dir = tempfile::tempdir().expect("temp data dir");
    let data_dir = dir.path().to_path_buf();
    let (sender, inbox) = channel();
    let commands = session::spawn(
        Class::Utility,
        {
            let data_dir = data_dir.clone();
            move || PanicAtDecision {
                data_dir: data_dir.clone(),
            }
        },
        Inbox::new(sender, || true),
    );

    // First panic at decision 7: ordinary GameStopped notice, no recovery marker yet.
    commands.send(SessionCommand::Concede(SessionId(1)));
    let first = inbox.recv().expect("first panic notifies client");
    assert_eq!(first, Input::Failure(app_client::Failure::GameStopped));
    assert!(
        !vellum_update::RecoveryMarker::exists(&data_dir),
        "a single panic does not write repeated-panic"
    );

    // Second panic at the same decision index in the same game: writes `repeated-panic` marker
    // and notifies with `Failure::RepeatedPanic` (which offers the console).
    commands.send(SessionCommand::Concede(SessionId(1)));
    let second = inbox.recv().expect("second panic notifies client");
    assert_eq!(second, Input::Failure(app_client::Failure::RepeatedPanic));
    let marker = vellum_update::RecoveryMarker::read(&data_dir)
        .expect("repeated panic writes recovery.json");
    assert_eq!(marker.reason, vellum_update::RecoveryReason::RepeatedPanic);
    assert!(
        marker.detail.contains("decision 7"),
        "detail names decision index: {}",
        marker.detail
    );

    commands.close();
}
