use std::sync::Arc;
use std::time::Duration;

use ignite_core::fakes::FakeClock;
use ignite_core::ids::{Handle, TicketId, TreeId};
use ignite_core::protocol::Class;
use ignite_core::time::Timestamp;

use super::*;

fn registry() -> (Arc<FakeClock>, Steps) {
    let clock = Arc::new(FakeClock::new(Timestamp::from_millis(1_000_000)));
    let steps = Steps::new(clock.clone());
    (clock, steps)
}

#[test]
fn deep_code_reaches_the_activity_entered_on_its_thread() {
    let (clock, steps) = registry();
    let activity = steps.begin(
        Kind::Verb("land".to_owned()),
        Work {
            class: Some(Class::Land),
            ..Work::default()
        },
    );
    step("before anything is entered");
    assert_eq!(class(), None);
    {
        let _entered = activity.enter();
        step("rebasing");
        clock.advance(30.0);
        step("building rust-tests in landing-3");
        clock.advance(90.0);
        let _wait = waiting("8 cores");
        clock.advance(60.0);
        assert_eq!(class(), Some(Class::Land));
        let view = activity.view();
        assert_eq!(
            view.step.as_deref(),
            Some("building rust-tests in landing-3")
        );
        assert_eq!(
            view.doing(),
            "building rust-tests in landing-3 (2 min), waiting for 8 cores (60 s)"
        );
        assert!((view.age_s - 180.0).abs() < 1e-9, "{}", view.age_s);
    }
    assert_eq!(activity.view().waiting_for, None);
    assert!(current().is_none());
}

#[test]
fn a_thread_spawned_for_the_work_can_enter_it() {
    let (_, steps) = registry();
    let activity = steps.begin(Kind::Loop("ignite-tip".to_owned()), Work::default());
    let _entered = activity.enter();
    let scope = current();
    std::thread::spawn(move || {
        let _entered = scope.as_ref().map(Activity::enter);
        set_class(Class::Tip);
        step("listing family rust");
    })
    .join()
    .unwrap();
    assert_eq!(activity.view().step.as_deref(), Some("listing family rust"));
    assert_eq!(class(), Some(Class::Tip));
}

#[test]
fn a_verb_update_keeps_the_daemons_build_cleanup_wait() {
    let (clock, steps) = registry();
    let idle = steps.begin(Kind::Verb("idle-job".to_owned()), Work::default());
    let _entered = idle.enter();
    let cleanup = waiting("cargo (PID 42) before cleaning build outputs in landing-3");
    clock.advance(20.0);

    idle.report(
        None,
        &["building product".to_owned()],
        Some(Class::Idle),
        None,
    );

    let view = idle.view();
    assert_eq!(
        view.waiting_for.as_deref(),
        Some("cargo (PID 42) before cleaning build outputs in landing-3")
    );
    assert!((view.waiting_s.unwrap() - 20.0).abs() < 1e-9);
    drop(cleanup);
    assert_eq!(idle.view().waiting_for.as_deref(), Some("building product"));
}

#[test]
fn a_stop_is_refused_once_the_work_says_it_may_not_be_interrupted() {
    let (_, steps) = registry();
    let landing = steps.begin(Kind::Verb("land".to_owned()), Work::default());
    let _entered = landing.enter();
    assert!(refuse_stop("its push to staging has begun"));
    assert_eq!(
        landing.request_stop(),
        Err("its push to staging has begun".to_owned())
    );
    assert!(!stop_requested());

    let other = steps.begin(Kind::Verb("test".to_owned()), Work::default());
    let _inner = other.enter();
    assert_eq!(other.request_stop(), Ok(()));
    assert!(stop_requested());
    assert!(!refuse_stop("too late"), "a stop already asked for wins");
}

#[test]
fn the_registry_finds_running_work_by_handle_and_tree_and_forgets_finished_work() {
    let (_, steps) = registry();
    let tree = TreeId::new("tree-04").unwrap();
    let land = steps.begin(
        Kind::Verb("land".to_owned()),
        Work {
            tree: Some(tree.clone()),
            ticket: Some(TicketId::new("Tqtj2").unwrap()),
            ..Work::default()
        },
    );
    let handle = Handle::new("L-2").unwrap();
    land.attach_handle(&handle);
    let round = steps.begin(Kind::Loop("ignite-idle".to_owned()), Work::default());
    assert_eq!(steps.live().len(), 2);
    assert!(steps.by_handle(&handle).is_some());
    let path = std::path::Path::new("/repo/trees/tree-04");
    assert_eq!(
        steps.in_tree(&tree, path).len(),
        1,
        "loops are not in a tree"
    );
    land.finish();
    assert!(land.wait_finished(Duration::ZERO));
    assert!(steps.by_handle(&handle).is_none());
    assert!(steps.in_tree(&tree, path).is_empty());
    drop(round);
    assert!(steps.live().is_empty(), "a dropped activity is not listed");
}

#[test]
fn a_subscriber_hears_each_step_and_wait_as_it_starts() {
    let (_, steps) = registry();
    let activity = steps.begin(Kind::Verb("land".to_owned()), Work::default());
    let heard = activity.subscribe();
    let _entered = activity.enter();
    step("rebasing onto staging");
    drop(waiting("the staging lease"));
    activity.finish();
    let lines: Vec<String> = heard.try_iter().collect();
    assert_eq!(
        lines,
        ["rebasing onto staging", "waiting for the staging lease"]
    );
}

/// A verb process sends its whole state with each `host-step`, and again after a failed call.
/// What did not change keeps its age, and only what is new reaches the client.
#[test]
fn a_remote_report_replaces_the_state_and_keeps_the_ages_of_what_stayed() {
    let (clock, steps) = registry();
    let activity = steps.begin(Kind::Verb("land".to_owned()), Work::default());
    let heard = activity.subscribe();
    let ticket = TicketId::new("Tq44s.9").unwrap();
    activity.report(
        Some("running the gate"),
        &["8 cores".to_owned()],
        Some(Class::Land),
        Some(&ticket),
    );
    clock.advance(60.0);
    activity.report(
        Some("running the gate"),
        &["8 cores".to_owned()],
        None,
        None,
    );
    let view = activity.view();
    assert_eq!(view.step_age_s, Some(60.0));
    assert_eq!(view.waiting_s, Some(60.0));
    assert_eq!(view.class, Some("land"));
    assert_eq!(view.ticket.as_deref(), Some("Tq44s.9"));
    activity.report(Some("pushing"), &[], None, None);
    let view = activity.view();
    assert_eq!(
        (view.step.as_deref(), view.step_age_s, view.waiting_for),
        (Some("pushing"), Some(0.0), None)
    );
    let lines: Vec<String> = heard.try_iter().collect();
    assert_eq!(
        lines,
        ["running the gate", "waiting for 8 cores", "pushing"]
    );
}

#[test]
fn status_shows_derived_capacity_and_the_current_fleet_state() {
    use crate::doctor::{CapacitySection, FleetSection, StatusVerb};
    use ignite_core::capacity::{MachineFacts, derive};
    use ignite_core::config::Os;
    use ignite_core::fleet::{FleetNotice, MachineState};

    let derived = derive(&MachineFacts {
        os: Os::Macos,
        logical_cores: 20,
        physical_cores: 12,
        memory_mb: 32_000,
        disk_total_gb: 930,
    });
    let status = StatusVerb::new(vec![
        Box::new(CapacitySection {
            derived,
            build_space: || (crate::trees::BuildSlots { total: 5, free: 3 }, None),
            worker_room: || 2,
        }),
        Box::new(FleetSection(|| {
            Some(FleetNotice {
                state: MachineState::ChecksOnly,
                state_actor: Some("operator".to_owned()),
                ..FleetNotice::default()
            })
        })),
    ]);
    let reply = status.render("machine", None, &[]);
    let data = reply.json.unwrap();
    let capacity = "2 express cores, 4 kept for tip builds, core floors 2 tip and 4 batch, \
                    2 landing trees, 5 build slots, 3 free, worker ceiling 40, room to start 2";
    let fleet = "machine is checks-only (set by operator)";
    assert_eq!(data["capacity"], serde_json::json!([capacity]));
    assert_eq!(data["fleet"], serde_json::json!([fleet]));
    assert!(reply.text.contains(capacity));
    assert!(reply.text.contains(fleet));
}

#[test]
fn express_commands_and_the_waits_between_passes_are_recorded_once() {
    use ignite_core::fakes::FakeHub;

    let wrapped = "uv run python select_targets.py -- cargo nextest run";
    let (clock, steps) = registry();
    let hub = Arc::new(FakeHub::default());
    let cache = crate::cache::ResultCache::new(
        ignite_store::local::open_in_memory().unwrap(),
        hub.clone(),
        "m-1".parse().unwrap(),
        clock.clone(),
    );
    let land = steps.begin(Kind::Verb("land".into()), Work::default());
    let _entered = land.enter();
    let began = clock.now();
    step("preparing express outputs");
    clock.advance(3.0);
    {
        let _command = uncovered::express_command("cargo fmt --check", 4);
        clock.advance(2.0);
    }
    {
        let _command = uncovered::express_command(wrapped, 4);
        clock.advance(68.0);
        uncovered::nextest_started(wrapped, 4);
        clock.advance(30.0);
        let running = land.wait_intervals();
        assert_eq!(running[uncovered::EXPRESS_COMMAND].len(), 3);
        assert_eq!(running[uncovered::STEP].len(), 1);
    }
    {
        let _wait = waiting("published products in use in tree-04");
        clock.advance(6.0);
    }
    {
        let _wait = waiting("a free landing tree");
        clock.advance(10.0);
    }
    {
        let _wait = waiting("published products in use in tree-04");
        clock.advance(0.5);
    }
    {
        let _wait = waiting("a free landing tree");
        clock.advance(10.0);
    }
    step("pushing to staging");
    clock.advance(40.0);
    cache.record_waits_and_disk(&land.test_snapshot(), "version");
    let rows = hub.stored_records();
    let commands: Vec<_> = rows
        .iter()
        .filter(|row| row.verb == "express-command")
        .map(|row| row.waiting_for.as_deref().unwrap())
        .collect();
    assert_eq!(
        commands,
        [
            "2 s: running express command [format] `cargo fmt --check` on 4 cores",
            &format!("68 s: running express command [nextest-build] `{wrapped}` on 4 cores"),
            &format!("30 s: running express command [nextest-run] `{wrapped}` on 4 cores"),
        ]
    );
    let mut spans: Vec<_> = rows
        .into_iter()
        .map(|row| {
            let end = row.at.seconds_since(began);
            (end - row.wall_s, end, row.verb, row.family.unwrap())
        })
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    for ((start, end, verb, family), (from, to, kind, cause)) in spans.iter().zip([
        (0.0, 3.0, "wait", "land:step"),
        (3.0, 5.0, "express-command", "land:express-command:format"),
        (
            5.0,
            73.0,
            "express-command",
            "land:express-command:nextest-build",
        ),
        (
            73.0,
            103.0,
            "express-command",
            "land:express-command:nextest-run",
        ),
        (103.0, 109.0, "wait", "land:outputs-in-use"),
        (109.0, 119.0, "wait", "land:landing-tree"),
        (119.0, 119.5, "wait", "land:outputs-in-use"),
        (119.5, 129.5, "wait", "land:landing-tree"),
        (129.5, 169.5, "wait", "land:step"),
    ]) {
        assert_eq!(
            (*start, *end, verb.as_str(), family.as_str()),
            (from, to, kind, cause)
        );
    }
    assert_eq!(spans.len(), 9);
}

#[test]
fn a_landing_retry_keeps_elapsed_time_and_counts_only_ready_continuation_as_idle() {
    let (clock, steps) = registry();
    let first_gate = clock.now();
    let first = steps.begin(Kind::Verb("land".into()), Work::default());
    {
        let _entered = first.enter();
        step("running the gate");
        let _gate = uncovered::covered();
        clock.advance(20.0);
        let _cores = waiting_for_cores("4 cores for the gate");
        clock.advance(5.0);
    }
    assert_eq!(first.test_snapshot().by, [("cores".into(), 5.0)]);
    first.finish();
    let refused = clock.now();

    // Another command from the previous turn is still running after the refusal.
    let previous_turn_ended = refused.plus_seconds(-2.0);
    clock.advance(10.0);
    let command_finished = clock.now();
    clock.advance(3.0);
    let resumed = clock.now();
    assert_eq!(
        waited::continuation_seconds(command_finished, Some(previous_turn_ended), resumed),
        3.0
    );

    // The worker edits and runs two overlapping commands before retrying the gate.
    clock.advance(8.0);
    let test = steps.begin(Kind::Verb("test".into()), Work::default());
    clock.advance(5.0);
    let run = steps.begin(Kind::Verb("run".into()), Work::default());
    clock.advance(20.0);
    test.finish();
    clock.advance(5.0);
    run.finish();

    let retry = steps.begin(Kind::Verb("land".into()), Work::default());
    {
        let _entered = retry.enter();
        step("running the gate");
        let _gate = uncovered::covered();
        clock.advance(14.0);
    }
    let last = retry.test_snapshot();
    assert!(last.by.is_empty());
    assert_eq!(last.started.seconds_since(refused), 51.0);
    assert_eq!(last.at.seconds_since(first_gate), 90.0);
}

#[test]
fn cloud_retry_waits_exclude_repair_commands_and_are_queued_once() {
    use ignite_core::fakes::FakeHub;
    use ignite_core::ids::{MachineId, SessionId};
    use ignite_core::protocol::client::{Exit, Reply};

    for overlapping in [false, true] {
        let (clock, _) = registry();
        let hub = Arc::new(FakeHub::default());
        let machine: MachineId = "cloud-worker".parse().unwrap();
        let session = SessionId::new("worker").unwrap();
        let tree: TreeId = "tree-01".parse().unwrap();
        let ticket: TicketId = "t.1".parse().unwrap();

        let dir = ignite_core::test_files::temp_dir();
        let path = dir.join(format!("cloud-retry-waits-{overlapping}.db"));
        let conn = || ignite_store::local::open(&path).unwrap();
        let handles =
            crate::handles::Handles::open(clock.clone(), Arc::new(std::sync::Mutex::new(conn())))
                .unwrap();
        let cache = Arc::new(crate::cache::ResultCache::new(
            conn(),
            hub.clone(),
            machine.clone(),
            clock.clone(),
        ));
        let records = crate::land::records::Records::new(&dir)
            .with_retry_records(cache.clone(), "old-build".to_owned());

        let start = |verb| handles.create(verb, Some(&session), Some(&tree));
        let finish = |handle| handles.finish(handle, Reply::text(Exit::Success, "done"));
        let first = start("land");
        let first_gate = clock.now();
        clock.advance(20.0);
        let existing = overlapping.then(|| start("run"));
        clock.advance(5.0);
        handles.finish(&first, Reply::text(Exit::CheckFailed, "refused"));
        let refused = clock.now();

        clock.advance(10.0);
        if let Some(existing) = &existing {
            finish(existing);
        }
        clock.advance(10.0);
        let test = overlapping.then(|| start("test"));
        clock.advance(5.0);
        let run = overlapping.then(|| start("run"));
        clock.advance(20.0);
        if let Some(test) = &test {
            finish(test);
        }
        clock.advance(5.0);
        let unrelated = handles.create("test", Some(&session), Some(&"tree-02".parse().unwrap()));
        clock.advance(5.0);
        let retry = start("land");
        let gap = records
            .retry_gap(&machine, &ticket, &first, &retry)
            .unwrap();
        assert_eq!(gap.from, refused);
        assert_eq!(gap.to.seconds_since(first_gate), 80.0);
        assert_eq!(gap.repair_s, if overlapping { 45.0 } else { 0.0 });
        assert_eq!(gap.unattributed_s, if overlapping { 10.0 } else { 55.0 });
        let json = serde_json::to_value(&gap).unwrap();
        let commands = json["commands"].as_array().unwrap();
        assert_eq!(commands.len(), if overlapping { 3 } else { 0 });
        if overlapping {
            assert_eq!(commands[1]["verb"], "test");
            assert_eq!(commands[2]["verb"], "run");
            assert_eq!(commands[2]["handle"], run.as_ref().unwrap().as_str());
            // The last run finishes after the retry starts, so it is measured as unfinished.
            assert_eq!(commands[2]["outcome"], "unfinished");
        }
        clock.advance(10.0);
        finish(&unrelated);
        if let Some(run) = &run {
            finish(run);
        }

        crate::outbox::flush(&conn(), hub.as_ref()).unwrap();
        let records = crate::land::records::Records::new(&dir)
            .with_retry_records(cache, "new-build".to_owned());
        let restarted = records
            .retry_gap(&machine, &ticket, &first, &retry)
            .unwrap();
        assert_eq!(serde_json::to_value(restarted).unwrap(), json);
        crate::outbox::flush(&conn(), hub.as_ref()).unwrap();
        assert_retry_records(&hub.stored_records(), refused, &gap, overlapping);
    }
}

fn assert_retry_records(
    rows: &[ignite_core::protocol::hub::Record],
    refused: Timestamp,
    gap: &crate::land::records::RetryGap,
    overlapping: bool,
) {
    let repair_rows: Vec<_> = rows
        .iter()
        .filter(|row| row.family.as_deref() == Some("land:retry-repair"))
        .collect();
    let wait_rows: Vec<_> = rows
        .iter()
        .filter(|row| row.family.as_deref() == Some("land:retry-wait"))
        .collect();
    let repair_total: f64 = repair_rows.iter().map(|row| row.wall_s).sum();
    let wait_total: f64 = wait_rows.iter().map(|row| row.wall_s).sum();
    assert_eq!(repair_total, gap.repair_s);
    assert_eq!(wait_total, gap.unattributed_s);
    assert_eq!(repair_total + wait_total, gap.to.seconds_since(gap.from));
    assert!(rows.iter().all(|row| row.cpu_s == 0.0));
    assert_eq!(wait_rows.len(), 1);
    assert_eq!(
        wait_rows[0].at.seconds_since(refused),
        if overlapping { 20.0 } else { 55.0 }
    );
    if overlapping {
        assert_eq!(
            repair_rows
                .iter()
                .map(|row| (row.at.seconds_since(refused), row.wall_s))
                .collect::<Vec<_>>(),
            [(10.0, 10.0), (55.0, 35.0)]
        );
    } else {
        assert!(repair_rows.is_empty());
    }
}

/// A landing keeps the dated gaps from successive daemon restarts. A later restoration
/// must keep both their durations and the evidence of whether the process survived.
#[test]
fn an_interrupted_pass_and_its_resumption_leave_no_interval_unrecorded() {
    use ignite_core::fakes::FakeHub;
    use ignite_core::ids::MachineId;
    use ignite_store::local::verb_waits;
    use uncovered::LandingResume;

    let (clock, _) = registry();
    let started = clock.now();
    let db = ignite_store::local::open_in_memory().unwrap();
    let handle: Handle = "L-1".parse().unwrap();
    let begin = || Steps::new(clock.clone()).begin(Kind::Verb("land".into()), Work::default());
    let first = begin();
    {
        let _entered = first.enter();
        step("taking a landing tree");
        clock.advance(20.0);
        verb_waits::set(&db, &first.waits_so_far(&handle)).unwrap();
    }
    clock.advance(40.0);
    let second = begin();
    second.resume_waits(
        verb_waits::get(&db, handle.as_str()).unwrap(),
        LandingResume::Continued,
    );
    {
        let _entered = second.enter();
        step("checking the staging tip");
        clock.advance(5.0);
        verb_waits::set(&db, &second.waits_so_far(&handle)).unwrap();
    }
    clock.advance(12.0);
    let third = begin();
    third.resume_waits(
        verb_waits::get(&db, handle.as_str()).unwrap(),
        LandingResume::Restarted,
    );
    {
        let _entered = third.enter();
        step("pushing");
        clock.advance(8.0);
    }

    let hub = Arc::new(FakeHub::default());
    let cache = crate::cache::ResultCache::new(
        db,
        hub.clone(),
        MachineId::new("cloud-machine").unwrap(),
        clock.clone(),
    );
    cache.record_waits_and_disk(&third.test_snapshot(), "version");

    let mut rows: Vec<_> = hub
        .stored_records()
        .into_iter()
        .map(|r| {
            (
                r.at.seconds_since(started),
                r.wall_s,
                r.family.unwrap(),
                r.waiting_for.unwrap(),
            )
        })
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(
        rows,
        [
            (
                20.0,
                20.0,
                "land:step".into(),
                "20 s: taking a landing tree".into()
            ),
            (
                60.0,
                40.0,
                "land:interrupted".into(),
                "40 s: the same landing process continued across the daemon restart".into()
            ),
            (
                65.0,
                5.0,
                "land:step".into(),
                "5 s: checking the staging tip".into()
            ),
            (
                77.0,
                12.0,
                "land:interrupted".into(),
                "12 s: the landing ran again after this checkpoint gap".into()
            ),
            (85.0, 8.0, "land:step".into(), "8 s: pushing".into()),
        ]
    );
}

/// `client-interface` ended long before `script`, and the step still named it.
#[test]
fn the_step_names_the_family_whose_listing_has_run_longest() {
    let (clock, steps) = registry();
    let activity = steps.begin(Kind::Verb("tip-round".to_owned()), Work::default());
    let _entered = activity.enter();
    step("verifying");
    let first = listing("oracle", "landing-2");
    clock.advance(60.0);
    let script = listing("script", "landing-2");
    clock.advance(60.0);
    let last = listing("client-interface", "landing-2");
    let doing = || activity.view().doing();
    assert_eq!(doing(), "listing family oracle in landing-2 (2 min)");
    drop(first);
    clock.advance(1800.0);
    assert_eq!(doing(), "listing family script in landing-2 (31 min)");
    drop(last);
    assert_eq!(doing(), "listing family script in landing-2 (31 min)");
    drop(script);
    assert_eq!(activity.view().step.as_deref(), Some("verifying"));
}
