//! Recovery starts without replaying a save. The player can decide what to do with it.

use std::sync::mpsc::channel;

use app_client::Input;
use app_client::command::{Reply, SessionCommand};
use vellum_client::console::ConsoleService;
use vellum_client::session::{self, Session};
use vellum_host::{Class, Inbox};
use vellum_session::SessionId;
use vellum_update::{RecoveryMarker, RecoveryReason};

#[test]
fn recovery_keeps_the_save_and_reason_until_exit() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path();
    let dirs = vellum_shell::Dirs {
        data: data.to_owned(),
        logs: data.join("logs"),
        bugs: data.join("bugs"),
    };
    let marker = RecoveryMarker::new(RecoveryReason::FrameHang, "hung in frame", "old");
    marker.write(data).unwrap();
    let requested = vellum_client::recovery::resolve_startup(data, Some("asked"), true);
    assert_eq!(requested.as_ref(), Some(&marker));

    let replays = data.join("replays");
    std::fs::create_dir_all(&replays).unwrap();
    let save = replays.join("1000-1.json");
    std::fs::write(&save, b"unreadable").unwrap();
    let (sender, rx) = channel();
    let inbox = Inbox::new(sender, || true);
    let mut live = session::Live::new(Some(dirs), inbox.clone()).with_recovery_mode(true);
    live.begin();
    assert!(matches!(rx.try_recv(), Ok(Input::Supplements(_))));
    assert!(matches!(rx.try_recv(), Ok(Input::Agents(_))));
    assert!(rx.try_recv().is_err());
    assert!(
        save.exists(),
        "startup must not move the damaged save aside"
    );

    live.run(SessionCommand::Resume);
    assert_eq!(RecoveryMarker::read(data), Some(marker));
    let service = ConsoleService::for_sessions(live.sessions(), inbox, Some(replays));
    service.set_recovery_reason(Some("frame-hang".to_owned()));
    assert!(service.run("exit-recovery").ok);
    assert!(!RecoveryMarker::exists(data));
    assert_eq!(service.recovery_reason(), None);
    assert!(rx.try_iter().any(|input| input == Input::LeaveRecovery));
    service.close();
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
