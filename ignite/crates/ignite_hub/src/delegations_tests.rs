use super::*;

use ignite_core::protocol::delegation::decode;

fn at(seconds: f64) -> Timestamp {
    Timestamp::parse("2026-12-01T00:00:00Z")
        .unwrap()
        .plus_seconds(seconds)
}

fn session(name: &str) -> CloudSessionId {
    CloudSessionId::new(name).unwrap()
}

fn ticket() -> TicketId {
    TicketId::new("T1.2").unwrap()
}

fn request(name: &str) -> DelegationRequest {
    DelegationRequest {
        name: name.to_owned(),
        args: vec!["find".to_owned(), "abc".to_owned()],
        run: None,
    }
}

fn fleet_run(hang_limit_s: u64) -> DelegationRequest {
    DelegationRequest {
        name: RUN_DELEGATE.to_owned(),
        args: vec!["sh".to_owned(), "-c".to_owned(), "x".repeat(1000)],
        run: Some(FleetRun {
            commit: ignite_core::ids::Commit::new("a".repeat(40)).unwrap(),
            class: "batch".to_owned(),
            hang_limit_s,
            keep: vec!["cards".to_owned()],
        }),
    }
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn result_of(read: Read) -> DelegationResult {
    match read {
        Read::Done(body) => decode(&body).unwrap().0,
        other => panic!("expected a result, got {other:?}"),
    }
}

#[test]
fn a_machine_that_runs_the_delegate_takes_it_and_its_session_reads_the_result_once() {
    let hub = Delegations::default();
    let (a, b) = (
        session("cse_aaaaaaaaaaaaaaaaaaaa"),
        session("cse_bbbbbbbbbbbbbbbbbbbb"),
    );
    let id = hub
        .submit(&ticket(), &a, &request("video"), &[], None, at(0.0))
        .unwrap();
    assert_eq!(hub.take(&names(&["other"]), "mac", at(1.0)), None);
    let job = hub.take(&names(&["video"]), "mac", at(1.0)).unwrap();
    assert_eq!((job.id.as_str(), job.args.len()), (id.as_str(), 2));
    assert_eq!(hub.take(&names(&["video"]), "mac2", at(1.0)), None);
    assert!(matches!(
        hub.read(&id, &a, Duration::ZERO, at(2.0)),
        Read::Pending(DelegationPending {
            state: DelegationState::Running,
            ..
        })
    ));
    assert_eq!(
        hub.finish(&id, "mac2", b"x".to_vec(), at(3.0)),
        Err(NotTaken::Unknown),
        "only the machine running it may send its result"
    );
    let done = DelegationResult {
        exit: Some(0),
        stdout: "hello".to_owned(),
        ..DelegationResult::default()
    };
    hub.finish(&id, "mac", encode(&done, &[]), at(3.0)).unwrap();
    assert_eq!(
        hub.read(&id, &b, Duration::ZERO, at(4.0)),
        Read::Unknown,
        "another session cannot read it"
    );
    assert_eq!(result_of(hub.read(&id, &a, Duration::ZERO, at(4.0))), done);
    assert_eq!(hub.read(&id, &a, Duration::ZERO, at(4.0)), Read::Unknown);
}

#[test]
fn a_read_waiting_for_a_result_returns_when_it_arrives() {
    let hub = Arc::new(Delegations::default());
    let a = session("cse_aaaaaaaaaaaaaaaaaaaa");
    let id = hub
        .submit(&ticket(), &a, &request("video"), &[], None, at(0.0))
        .unwrap();
    hub.take(&names(&["video"]), "mac", at(1.0)).unwrap();
    let sender = {
        let (hub, id) = (hub.clone(), id.clone());
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(50));
            hub.finish(
                &id,
                "mac",
                encode(&DelegationResult::default(), &[]),
                at(2.0),
            )
            .unwrap();
        })
    };
    let read = hub.read(&id, &a, Duration::from_secs(10), at(2.0));
    sender.join().unwrap();
    assert!(matches!(read, Read::Done(_)), "{read:?}");
}

#[test]
fn a_command_nobody_takes_or_finishes_fails_with_the_reason() {
    let hub = Delegations::default();
    let a = session("cse_aaaaaaaaaaaaaaaaaaaa");
    // A machine that serves `video` asked once, then took nothing.
    hub.note_ask(&names(&["video"]), at(0.0));
    let queued = hub
        .submit(&ticket(), &a, &request("video"), &[], None, at(0.0))
        .unwrap();
    let error = result_of(hub.read(&queued, &a, Duration::ZERO, at(QUEUED_FOR_S)))
        .error
        .unwrap();
    assert!(
        error.contains("no fleet machine that runs `video`"),
        "{error}"
    );

    let running = hub
        .submit(&ticket(), &a, &request("video"), &[], None, at(100.0))
        .unwrap();
    hub.take(&names(&["video"]), "mac", at(100.0)).unwrap();
    let late = at(100.0 + RUNNING_FOR_S);
    let error = result_of(hub.read(&running, &a, Duration::ZERO, late))
        .error
        .unwrap();
    assert!(error.starts_with("mac took the command"), "{error}");
}

#[test]
fn a_video_request_that_times_out_says_where_it_got_to() {
    let hub = Delegations::default();
    let a = session("cse_aaaaaaaaaaaaaaaaaaaa");
    let submit = |when| {
        hub.note_ask(&names(&["video"]), at(when));
        hub.submit(&ticket(), &a, &request("video"), &[], None, at(when))
            .unwrap()
    };
    let error = |id: &str, when| {
        result_of(hub.read(id, &a, Duration::ZERO, at(when)))
            .error
            .unwrap()
    };

    let running = submit(0.0);
    hub.take(&names(&["video"]), "mac", at(40.0)).unwrap();
    let why = error(&running, 40.0 + RUNNING_FOR_S);
    assert!(why.contains("after 40 seconds in the queue"), "{why}");
    assert!(why.contains("never said the command stopped"), "{why}");

    let uploading = submit(1000.0);
    hub.take(&names(&["video"]), "mac", at(1000.0)).unwrap();
    hub.progress(&uploading, "mac", "stopped after 9 seconds", at(1200.0))
        .unwrap();
    // The report does not restart the wait for the result.
    let why = error(&uploading, 1000.0 + RUNNING_FOR_S);
    assert!(why.ends_with("stopped after 9 seconds"), "{why}");
}

#[test]
fn a_machine_that_asks_again_without_a_result_stopped_the_command() {
    let hub = Delegations::default();
    let a = session("cse_aaaaaaaaaaaaaaaaaaaa");
    let id = hub
        .submit(&ticket(), &a, &request("video"), &[], None, at(0.0))
        .unwrap();
    hub.take(&names(&["video"]), "mac", at(1.0)).unwrap();
    // Neither another machine's ask nor this machine's fleet run loop says it stopped.
    hub.take(&names(&["video"]), "mac2", at(2.0));
    hub.take(&names(&[RUN_DELEGATE]), "mac", at(2.0));
    assert!(matches!(
        hub.read(&id, &a, Duration::ZERO, at(2.0)),
        Read::Pending(_)
    ));
    hub.take(&names(&["video"]), "mac", at(3.0));
    let why = result_of(hub.read(&id, &a, Duration::ZERO, at(3.0)))
        .error
        .unwrap();
    assert!(why.starts_with("mac asked for another command"), "{why}");
    assert_eq!(
        hub.finish(&id, "mac", b"late".to_vec(), at(4.0)),
        Err(NotTaken::Unknown),
        "exactly one result"
    );
}

#[test]
fn requests_past_a_sessions_limit_or_malformed_are_refused() {
    let hub = Delegations::default();
    let a = session("cse_aaaaaaaaaaaaaaaaaaaa");
    for _ in 0..MAX_PENDING_PER_SESSION {
        hub.submit(&ticket(), &a, &request("video"), &[], None, at(0.0))
            .unwrap();
    }
    assert!(matches!(
        hub.submit(&ticket(), &a, &request("video"), &[], None, at(0.0)),
        Err(Refused::Busy(_))
    ));
    let b = session("cse_bbbbbbbbbbbbbbbbbbbb");
    hub.submit(&ticket(), &b, &request("video"), &[], None, at(0.0))
        .unwrap();
    assert!(matches!(
        hub.submit(&ticket(), &b, &request("Video!"), &[], None, at(0.0)),
        Err(Refused::Invalid(_))
    ));
    let mut long = request("video");
    long.args.push("x".repeat(MAX_DELEGATE_ARG_BYTES + 1));
    assert!(matches!(
        hub.submit(&ticket(), &b, &long, &[], None, at(0.0)),
        Err(Refused::Invalid(_))
    ));
}

#[test]
fn listeners_of_one_database_share_the_commands() {
    let path = Path::new("/nonexistent/delegations-test/hub.db");
    assert!(Arc::ptr_eq(
        &Delegations::for_database(path),
        &Delegations::for_database(path)
    ));
    assert!(!Arc::ptr_eq(
        &Delegations::for_database(path),
        &Delegations::for_database(Path::new("/nonexistent/other/hub.db"))
    ));
}

fn daemon(name: &str, version: &str) -> Daemon {
    Daemon {
        name: name.to_owned(),
        version: version.to_owned(),
    }
}

#[test]
fn a_delegate_no_running_daemon_serves_is_refused_at_once_naming_their_versions() {
    let hub = Delegations::default();
    let a = session("cse_aaaaaaaaaaaaaaaaaaaa");
    let daemons = [daemon("mac", "0be0f08cd"), daemon("mac2", "0be0f08cd")];
    // Two fake daemons: `mac` asks for `video` only, and `mac2` serves nothing.
    hub.note_ask(&names(&["video"]), at(0.0));
    let later = at(LISTEN_FOR_S + 1.0);

    let refused = hub.submit(&ticket(), &a, &request("efficiency"), &daemons, None, later);
    let Err(Refused::Unserved(message)) = refused else {
        panic!("expected a refusal, got {refused:?}");
    };
    assert!(
        message.contains("`efficiency` is not a delegate in the hub's ignite.toml"),
        "{message}"
    );
    assert!(
        message.contains("0be0f08cd (mac), 0be0f08cd (mac2)"),
        "{message}"
    );
    assert!(
        message.contains("without adding `needs:fleet`"),
        "{message}"
    );

    let id = hub
        .submit(&ticket(), &a, &request("video"), &daemons, None, later)
        .unwrap();
    assert!(hub.take(&names(&["video"]), "mac", later).is_some());
    assert!(matches!(
        hub.read(&id, &a, Duration::ZERO, later),
        Read::Pending(_)
    ));
}

/// A daemon whose delegate is declared and that reports to the hub is not waiting for an
/// update, so the refusal does not say it is.
#[test]
fn a_declared_delegate_nobody_asks_for_is_refused_naming_its_machine() {
    let text = ignite_core::test_files::read_to_string("ignite.toml").unwrap();
    let config = ignite_core::config::Config::parse("ignite.toml", &text).unwrap();
    let delegates = &config.pool.cloud.as_ref().unwrap().delegates;
    let hub = Delegations::default();
    let a = session("cse_aaaaaaaaaaaaaaaaaaaa");
    hub.note_ask(&names(&["video"]), at(0.0));
    let refused = hub.submit(
        &ticket(),
        &a,
        &request("efficiency"),
        &[daemon("jarvis", "0be0f08cd")],
        Some(delegates),
        at(LISTEN_FOR_S + 1.0),
    );
    let Err(Refused::Unserved(message)) = refused else {
        panic!("expected a refusal, got {refused:?}");
    };
    assert!(
        message.contains("declares the delegate, pinned to `jarvis`"),
        "{message}"
    );
    assert!(!message.contains("release branch"), "{message}");
}

/// A machine that runs fleet runs asks for them apart from its delegates, so that ask must not
/// make the hub forget the delegates it asked for a moment before.
#[test]
fn a_machines_fleet_run_ask_leaves_its_delegates_served() {
    let hub = Delegations::default();
    let a = session("cse_aaaaaaaaaaaaaaaaaaaa");
    let delegates = names(&["efficiency", "video"]);
    hub.ask(&delegates, None, "m-hub", Some("jarvis"), at(0.0));
    let later = at(LISTEN_FOR_S + 1.0);
    hub.ask(&delegates, None, "m-hub", Some("jarvis"), later);
    hub.ask(
        &names(&[RUN_DELEGATE]),
        None,
        "m-hub",
        Some("jarvis"),
        later,
    );
    hub.submit(&ticket(), &a, &request("efficiency"), &[], None, later)
        .unwrap();
}

#[test]
fn a_hub_that_just_started_does_not_count_a_delegate_as_unserved() {
    let hub = Delegations::default();
    let a = session("cse_aaaaaaaaaaaaaaaaaaaa");
    // Nobody has asked yet, but the hub has only just started listening.
    hub.submit(&ticket(), &a, &request("video"), &[], None, at(0.0))
        .unwrap();
}

#[test]
fn a_fleet_run_lives_on_its_progress_and_its_result_is_kept_for_hours() {
    let hub = Delegations::default();
    let a = session("cse_aaaaaaaaaaaaaaaaaaaa");
    hub.note_ask(&names(&[RUN_DELEGATE]), at(0.0));
    assert!(matches!(
        hub.submit(&ticket(), &a, &fleet_run(3600), &[], None, at(1.0)),
        Err(Refused::Invalid(_))
    ));
    let mut unnamed = fleet_run(6 * 3600);
    unnamed.name = "video".to_owned();
    assert!(matches!(
        hub.submit(&ticket(), &a, &unnamed, &[], None, at(1.0)),
        Err(Refused::Invalid(_))
    ));
    let id = hub
        .submit(&ticket(), &a, &fleet_run(6 * 3600), &[], None, at(1.0))
        .expect("a long command is a fleet run, with arguments longer than a delegate's");
    assert!(
        hub.take(&names(&[RUN_DELEGATE]), "mac", at(400.0))
            .is_some()
    );
    assert_eq!(
        hub.progress(&id, "mac2", "game 1", at(500.0)),
        Err(NotTaken::Unknown)
    );
    // Hours of running, with progress every few minutes, keep it alive.
    let mut now = 400.0;
    for game in 0..40 {
        now += 300.0;
        hub.progress(&id, "mac", &format!("game {game} of 40\nmore"), at(now))
            .unwrap();
    }
    assert_eq!(
        hub.read(&id, &a, Duration::ZERO, at(now + 1.0)),
        Read::Pending(DelegationPending {
            state: DelegationState::Running,
            machine: Some("mac".to_owned()),
            progress: Some("game 39 of 40".to_owned()),
            last_report_ms: Some(at(now).millis()),
        })
    );
    // A busy machine asks again only when the run ends, so the hub still counts it as serving.
    let second = session("cse_bbbbbbbbbbbbbbbbbbbb");
    assert!(
        hub.submit(
            &ticket(),
            &second,
            &fleet_run(6 * 3600),
            &[],
            None,
            at(now + 1.0)
        )
        .is_ok()
    );
    let done = DelegationResult {
        exit: Some(0),
        deleted: vec!["cards/old.rs".to_owned()],
        ..DelegationResult::default()
    };
    hub.finish(&id, "mac", encode(&done, &[]), at(now + 2.0))
        .unwrap();
    assert_eq!(
        result_of(hub.read(&id, &a, Duration::ZERO, at(now + 3.0 * 3600.0))),
        done
    );
}

#[test]
fn a_restarted_runner_cannot_finish_its_previous_attempt_over_the_new_one() {
    let hub = Delegations::default();
    let session = session("cse_aaaaaaaaaaaaaaaaaaaa");
    let names = names(&[RUN_DELEGATE]);
    let request = fleet_run(6 * 3600);
    let submit = |now| {
        hub.submit(&ticket(), &session, &request, &[], None, at(now))
            .unwrap()
    };
    let ask = |machine, now| hub.ask(&names, None, machine, None, at(now));
    let first = submit(0.0);
    assert_eq!(ask("mac", 1.0).unwrap().id, first);
    hub.progress(&first, "mac", "compiling", at(60.0)).unwrap();
    assert!(ask("other", 61.0).is_none());
    assert!(
        hub.ask(&["video".into()], None, "mac", None, at(62.0))
            .is_none()
    );
    assert!(ask("mac", 59.0).is_none());
    hub.progress(&first, "mac", "compiling", at(120.0)).unwrap();

    // A fresh fleet ask after a restart ends the abandoned attempt even with no queued work.
    assert!(ask("mac", 121.0).is_none());
    let second = submit(122.0);
    assert_eq!(ask("mac", 123.0).unwrap().id, second);
    let done = DelegationResult {
        exit: Some(0),
        ..Default::default()
    };
    assert_eq!(
        hub.finish(&first, "mac", encode(&done, &[]), at(124.0)),
        Err(NotTaken::Unknown)
    );
    assert_eq!(
        hub.progress(&first, "mac", "late", at(125.0)),
        Err(NotTaken::Unknown)
    );
    let failed = result_of(hub.read(&first, &session, Duration::ZERO, at(126.0)));
    assert!(failed.error.unwrap().contains("restarted"));
    hub.finish(&second, "mac", encode(&done, &[]), at(127.0))
        .unwrap();
    assert_eq!(
        result_of(hub.read(&second, &session, Duration::ZERO, at(128.0))),
        done
    );
    assert!(ask("mac", 129.0).is_none());
}

#[test]
fn a_fleet_run_whose_machine_goes_silent_fails() {
    let hub = Delegations::default();
    let a = session("cse_aaaaaaaaaaaaaaaaaaaa");
    let id = hub
        .submit(&ticket(), &a, &fleet_run(6 * 3600), &[], None, at(0.0))
        .unwrap();
    hub.take(&names(&[RUN_DELEGATE]), "mac", at(1.0)).unwrap();
    hub.progress(&id, "mac", "game 1", at(300.0)).unwrap();
    let failed = result_of(hub.read(&id, &a, Duration::ZERO, at(300.0 + RUN_SILENT_FOR_S)));
    assert!(failed.error.unwrap().contains("mac took the command"));
}

/// Only the hub's machine holds the records the `efficiency` delegate queries, so the delegate
/// that `ignite.toml` declares is pinned there, and no other machine takes its commands.
#[test]
fn the_declared_efficiency_delegate_goes_only_to_the_hub_machine() {
    let text = ignite_core::test_files::read_to_string("ignite.toml").unwrap();
    let config = ignite_core::config::Config::parse("ignite.toml", &text).unwrap();
    let delegates = &config.pool.cloud.as_ref().unwrap().delegates;
    let pinned = delegates["efficiency"]
        .machine
        .as_deref()
        .expect("`efficiency` names the machine that runs it");
    assert!(
        config
            .machine_offers(pinned)
            .contains(delegates["efficiency"].capability.as_str()),
        "{pinned} must offer what the delegate needs"
    );

    let hub = Delegations::default();
    let a = session("cse_aaaaaaaaaaaaaaaaaaaa");
    let asked = names(&["efficiency", "video"]);
    // Another machine asks for both, as a daemon whose configuration predates the pin does.
    assert_eq!(
        hub.ask(&asked, Some(delegates), "m-other", Some("other"), at(0.0)),
        None
    );
    // An unregistered machine (no hostname) does not satisfy a pinned delegate either.
    assert_eq!(
        hub.ask(&asked, Some(delegates), "m-unknown", None, at(0.0)),
        None
    );
    let later = at(LISTEN_FOR_S + 1.0);
    assert!(
        matches!(
            hub.submit(&ticket(), &a, &request("efficiency"), &[], None, later),
            Err(Refused::Unserved(_))
        ),
        "a machine the delegate is not pinned to does not count as serving it"
    );

    // Its hostname may differ in case from the name in the configuration, and its ID differs
    // from its hostname.
    let shouting = pinned.to_uppercase();
    assert_eq!(
        hub.ask(&asked, Some(delegates), "m-hub", Some(&shouting), later),
        None
    );
    let id = hub
        .submit(&ticket(), &a, &request("efficiency"), &[], None, later)
        .unwrap();
    assert_eq!(
        hub.ask(&asked, Some(delegates), "m-other", Some("other"), later),
        None
    );
    let job = hub.ask(&asked, Some(delegates), "m-hub", Some(&shouting), later);
    assert_eq!(job.map(|job| job.id), Some(id));
}
