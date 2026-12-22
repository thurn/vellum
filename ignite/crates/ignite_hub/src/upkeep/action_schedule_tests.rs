//! Scheduled dashboard actions requested on upkeep passes.

use std::cell::Cell;

use rusqlite::Connection;
use serde_json::json;

use ignite_core::actions::{
    Action, ActionClass, ActionProgress, ActionRef, Actions, RunState, UNCLAIMED_SECONDS,
};
use ignite_core::fleet::MachineState;
use ignite_core::protocol::tickets::{Status, TicketQuery};
use ignite_core::shutdown::Shutdown;
use ignite_core::time::Timestamp;
use ignite_core::traits::Clock;
use ignite_store::hub::{self, action_runs, fleet_settings, tickets};

use super::Upkeep;
use super::tests::start;
use crate::routes::dispatch::tests::post;

fn action(id: &str, every_minutes: Option<u32>, at: Option<&str>) -> Action {
    Action {
        id: id.to_owned(),
        label: id.to_owned(),
        machine: "m1".to_owned(),
        command: vec!["make".to_owned()],
        group: None,
        confirm: None,
        steps: Vec::new(),
        limit_minutes: 60.0,
        every_minutes,
        at: at.map(str::to_owned),
        reference: ActionRef::Staging,
        class: ActionClass::Default,
    }
}

fn upkeep(run: Vec<Action>) -> Upkeep {
    Upkeep::new(None)
        .unwrap()
        .with_actions(Actions {
            heading: "Actions".to_owned(),
            run,
        })
        .with_local_offset(|| 0)
}

fn pass(upkeep: &mut Upkeep, conn: &mut Connection, now: Timestamp) -> Vec<i64> {
    upkeep.pass(conn, now).unwrap().actions_requested
}

fn register(conn: &mut Connection, now: Timestamp) {
    let machine = json!({"machine": "m-1", "name": "m1", "os": "macos", "cores": 4,
                         "memory_mb": 8192, "families": [], "version": "d97ed0e"});
    assert_eq!(post(conn, "/machines/register", &machine, now).0, 200);
}

fn heartbeat(conn: &mut Connection, now: Timestamp, booted_at: Option<Timestamp>) {
    let beat = json!({"machine": "m-1", "version": "d97ed0e", "workers": [],
                      "booted_at": booted_at});
    let (status, reply) = post(conn, "/machines/heartbeat", &beat, now);
    assert_eq!(status, 200, "{reply}");
}

fn plan_shutdown(conn: &mut Connection, at: Timestamp, now: Timestamp) {
    let mut settings = fleet_settings::settings(conn).unwrap();
    settings
        .machines
        .entry("m1".to_owned())
        .or_default()
        .shutdown = Some(Shutdown::new(at, now));
    assert!(matches!(
        fleet_settings::put(conn, settings.version, settings, "operator", now).unwrap(),
        fleet_settings::PutOutcome::Stored(_)
    ));
}

fn finish(conn: &Connection, run: i64, now: Timestamp) {
    end(conn, run, RunState::Succeeded, now);
}

fn end(conn: &Connection, run: i64, state: RunState, now: Timestamp) {
    action_runs::take_orders(conn, "m1", now).unwrap();
    let report = ActionProgress {
        run,
        state,
        step: None,
        commit: None,
        message: (state == RunState::Failed).then(|| "exited with status 1".to_owned()),
        log: Some(format!("{}\nerror: upload refused\n", "x".repeat(10_000))),
    };
    action_runs::progress(conn, "m1", &report, now).unwrap();
}

#[test]
fn a_slow_pass_delivers_each_due_action_on_the_first_heartbeat() {
    let mut conn = hub::open_in_memory().unwrap();
    let clock = start();
    let due = clock.now();
    register(&mut conn, due);
    let mut upkeep = upkeep(vec![
        action("hourly", Some(60), None),
        action("daily", None, Some("02:00")),
    ]);
    // Twelve minutes elapse between the start of the pass and the first insert.
    let read_clock = || {
        let now = clock.now();
        clock.set(due.plus_seconds(720.0));
        now
    };
    let runs = upkeep
        .pass_with_backup_space(&mut conn, read_clock, &super::disk_space)
        .unwrap()
        .actions_requested;
    assert_eq!(runs.len(), 2);
    let beat = json!({"machine": "m-1", "version": "d97ed0e", "workers": []});
    clock.advance(5.0);
    let (status, reply) = post(&mut conn, "/machines/heartbeat", &beat, clock.now());
    assert_eq!(status, 200, "{reply}");
    assert_eq!(
        reply["actions"],
        json!([
            {"run": runs[0], "action": "hourly"},
            {"run": runs[1], "action": "daily"}
        ])
    );
    clock.advance(5.0);
    let (status, reply) = post(&mut conn, "/machines/heartbeat", &beat, clock.now());
    assert_eq!(status, 200, "{reply}");
    assert!(reply.get("actions").is_none(), "{reply}");
    for run in runs {
        finish(&conn, run, clock.now());
    }
    // The original schedule still governs the next run.
    assert_eq!(
        pass(&mut upkeep, &mut conn, due.plus_seconds(3600.0)).len(),
        1
    );
}

#[test]
fn a_planned_outage_defers_an_interval_until_the_host_returns() {
    let mut conn = hub::open_in_memory().unwrap();
    let clock = start();
    register(&mut conn, clock.now());
    let shutdown = clock.now().plus_seconds(12.0 * 60.0);
    plan_shutdown(&mut conn, shutdown, clock.now());
    let mut upkeep = upkeep(vec![action("pull", Some(30), None)]);
    let initial = pass(&mut upkeep, &mut conn, clock.now());
    assert_eq!(initial.len(), 1);
    clock.advance(5.0);
    finish(&conn, initial[0], clock.now());
    heartbeat(&mut conn, shutdown, None);

    // The first due pass comes 18 minutes after the final heartbeat.
    clock.set(shutdown.plus_seconds(18.0 * 60.0));
    for _ in 0..3 {
        let report = upkeep.pass(&mut conn, clock.now()).unwrap();
        assert!(report.actions_requested.is_empty(), "{report:?}");
        assert!(report.tickets_filed.is_empty(), "{report:?}");
        clock.advance(30.0 * 60.0);
    }
    let latest = action_runs::latest(&conn, "pull", clock.now())
        .unwrap()
        .unwrap();
    assert_eq!(latest.id, initial[0]);

    heartbeat(
        &mut conn,
        clock.now(),
        Some(clock.now().plus_seconds(-60.0)),
    );
    let caught_up = pass(&mut upkeep, &mut conn, clock.now());
    assert_eq!(caught_up.len(), 1);
    clock.advance(5.0);
    finish(&conn, caught_up[0], clock.now());
    assert!(pass(&mut upkeep, &mut conn, clock.now()).is_empty());
}

#[test]
fn a_live_host_takes_scheduled_actions_during_its_drain() {
    let mut conn = hub::open_in_memory().unwrap();
    let clock = start();
    register(&mut conn, clock.now());
    plan_shutdown(&mut conn, clock.now().plus_seconds(1_800.0), clock.now());
    let mut upkeep = upkeep(vec![action("pull", Some(15), None)]);
    let first = pass(&mut upkeep, &mut conn, clock.now());
    assert_eq!(first.len(), 1);
    finish(&conn, first[0], clock.now());
    assert_eq!(
        fleet_settings::settings(&conn).unwrap().machine("m1").state,
        MachineState::Off
    );

    clock.advance(900.0);
    heartbeat(&mut conn, clock.now(), None);
    assert_eq!(pass(&mut upkeep, &mut conn, clock.now()).len(), 1);
}

#[test]
fn a_daily_action_stays_due_when_its_host_returns_before_the_next_slot() {
    let mut conn = hub::open_in_memory().unwrap();
    let clock = start();
    register(&mut conn, clock.now());
    plan_shutdown(&mut conn, clock.now().plus_seconds(1_800.0), clock.now());
    let actions = vec![
        action("daily", None, Some("13:00")),
        action("manual", None, Some("13:00")),
    ];
    clock.advance(3_600.0);
    assert!(pass(&mut upkeep(actions.clone()), &mut conn, clock.now()).is_empty());
    assert!(
        action_runs::latest(&conn, "daily", clock.now())
            .unwrap()
            .is_none()
    );
    // An operator can request an action during the outage and satisfy its schedule.
    let pressed = action_runs::request(&conn, "manual", "m1", "operator", clock.now())
        .unwrap()
        .unwrap();

    // Return on the next date before its daily slot, with a new upkeep instance.
    clock.advance(12.0 * 3_600.0);
    heartbeat(
        &mut conn,
        clock.now(),
        Some(clock.now().plus_seconds(-60.0)),
    );
    let mut upkeep = upkeep(actions);
    let caught_up = pass(&mut upkeep, &mut conn, clock.now());
    assert_eq!(caught_up.len(), 1);
    let manual = action_runs::latest(&conn, "manual", clock.now())
        .unwrap()
        .unwrap();
    assert_eq!(manual.id, pressed.id);
    assert_eq!(manual.state, RunState::Failed);
    clock.advance(5.0);
    finish(&conn, caught_up[0], clock.now());
    assert!(pass(&mut upkeep, &mut conn, clock.now()).is_empty());
}

#[test]
fn a_due_action_is_requested_once_and_not_while_its_run_is_open() {
    let mut conn = hub::open_in_memory().unwrap();
    let t0 = start().now();
    let mut upkeep = upkeep(vec![
        action("hourly", Some(60), None),
        action("button", None, None),
    ]);
    let first = pass(&mut upkeep, &mut conn, t0);
    assert_eq!(first.len(), 1);
    let run = action_runs::get(&conn, first[0]).unwrap().unwrap();
    assert_eq!(
        (run.action.as_str(), run.requested_by.as_str()),
        ("hourly", "ignite-schedule")
    );
    // The next pass, a minute later, requests nothing: the run is open and not yet due.
    assert!(pass(&mut upkeep, &mut conn, t0.plus_seconds(60.0)).is_empty());
    // An hour on, the run is due again but still open, so nothing is requested.
    action_runs::take_orders(&conn, "m1", t0.plus_seconds(60.0)).unwrap();
    let running = ActionProgress {
        run: run.id,
        state: RunState::Running,
        step: None,
        commit: None,
        message: None,
        log: None,
    };
    let hour = t0.plus_seconds(3_600.0);
    action_runs::progress(&conn, "m1", &running, hour).unwrap();
    assert!(pass(&mut upkeep, &mut conn, hour).is_empty());
    // Once it ends, the next run is requested.
    finish(&conn, run.id, hour.plus_seconds(10.0));
    assert_eq!(
        pass(&mut upkeep, &mut conn, hour.plus_seconds(20.0)).len(),
        1
    );
}

#[test]
fn a_scheduled_run_can_be_taken_after_a_slow_upkeep_pass() {
    let mut conn = hub::open_in_memory().unwrap();
    let started_at = start().now();
    let scheduled_at = started_at.plus_seconds(UNCLAIMED_SECONDS + 1.0);
    let next_read = Cell::new(started_at);
    let mut upkeep = upkeep(vec![action("hourly", Some(60), None)]);
    let report = upkeep
        .pass_with_backup_space(&mut conn, || next_read.replace(scheduled_at), &|_| {
            unreachable!("backups are disabled")
        })
        .unwrap();
    let [run] = report.actions_requested.as_slice() else {
        panic!("expected one run: {report:?}");
    };

    let orders = action_runs::take_orders(&conn, "m1", scheduled_at.plus_seconds(1.0)).unwrap();
    assert_eq!(orders.len(), 1);
    assert_eq!(orders[0].run, *run);
}

#[test]
fn a_daily_action_runs_beside_another_action_on_its_machine() {
    let mut conn = hub::open_in_memory().unwrap();
    // 12:00 UTC: the daily time has passed today.
    let t0 = start().now();
    let pressed = action_runs::request(&conn, "button", "m1", "derek", t0)
        .unwrap()
        .unwrap();
    let mut upkeep = upkeep(vec![
        action("nightly", None, Some("02:00")),
        action("button", None, None),
    ]);
    let requested = pass(&mut upkeep, &mut conn, t0);
    assert_eq!(requested.len(), 1);
    assert_ne!(requested[0], pressed.id);
    let orders = action_runs::take_orders(&conn, "m1", t0).unwrap();
    assert_eq!(orders.len(), 2);
    finish(&conn, requested[0], t0.plus_seconds(60.0));
    // Done for today; tomorrow at 02:00 the next is due.
    assert!(pass(&mut upkeep, &mut conn, t0.plus_seconds(13.0 * 3_600.0)).is_empty());
    assert_eq!(
        pass(&mut upkeep, &mut conn, t0.plus_seconds(14.0 * 3_600.0)).len(),
        1
    );
}

#[test]
fn a_failed_scheduled_run_files_one_ticket_and_later_failures_comment() {
    let mut conn = hub::open_in_memory().unwrap();
    let t0 = start().now();
    let mut upkeep = upkeep(vec![action("nightly", Some(60), None)]);
    // A person presses the button, and the run fails: the settings menu shows it, so nothing
    // is filed.
    let pressed = action_runs::request(&conn, "nightly", "m1", "derek", t0)
        .unwrap()
        .unwrap();
    end(&conn, pressed.id, RunState::Failed, t0.plus_seconds(10.0));
    let report = upkeep.pass(&mut conn, t0.plus_seconds(20.0)).unwrap();
    assert!(report.tickets_filed.is_empty(), "{report:?}");
    // The press counts as the last request, so the schedule's run comes an hour later.
    let hour = t0.plus_seconds(3_600.0);
    let first = pass(&mut upkeep, &mut conn, hour);
    end(&conn, first[0], RunState::Failed, hour.plus_seconds(10.0));
    let report = upkeep.pass(&mut conn, hour.plus_seconds(20.0)).unwrap();
    assert_eq!(report.tickets_filed.len(), 1, "{report:?}");
    let id = report.tickets_filed[0].clone();
    let ticket = tickets::load(&conn, &id).unwrap().unwrap();
    assert!(ticket.labels.contains(&"schedule:nightly".to_owned()));
    let body = ticket.body.clone();
    assert!(body.contains("error: upload refused"), "{body}");
    assert!(body.contains("exited with status 1"), "{body}");
    // Only the end of the output: the 10,000 bytes before it are cut to the last 4 KiB.
    assert!(body.len() < 5_000, "{}", body.len());
    // The same run is never reported twice.
    assert!(
        upkeep
            .pass(&mut conn, hour.plus_seconds(30.0))
            .unwrap()
            .tickets_filed
            .is_empty()
    );
    // The next scheduled run fails too: a comment on the open ticket, and no new ticket.
    let two = t0.plus_seconds(2.0 * 3_600.0);
    let second = pass(&mut upkeep, &mut conn, two);
    end(&conn, second[0], RunState::Failed, two.plus_seconds(10.0));
    let report = upkeep.pass(&mut conn, two.plus_seconds(20.0)).unwrap();
    assert_eq!(report.tickets_filed, vec![id.clone()]);
    assert_eq!(tickets::comments(&conn, &id).unwrap().len(), 1);
    let open: Vec<_> = tickets::list(&conn, &TicketQuery::default(), two)
        .unwrap()
        .into_iter()
        .filter(|t| t.labels.contains(&"schedule:nightly".to_owned()))
        .collect();
    assert_eq!(open.len(), 1);
    // A later run succeeds, and upkeep closes the ticket once the action has stayed clear.
    let three = t0.plus_seconds(3.0 * 3_600.0);
    let third = pass(&mut upkeep, &mut conn, three);
    finish(&conn, third[0], three.plus_seconds(10.0));
    upkeep.pass(&mut conn, three.plus_seconds(20.0)).unwrap();
    let ticket = tickets::load(&conn, &id).unwrap().unwrap();
    assert_eq!(ticket.status, Status::Open);
    let report = upkeep.pass(&mut conn, three.plus_seconds(3_700.0)).unwrap();
    assert_eq!(report.tickets_closed, vec![id.clone()]);
}

#[test]
fn missed_pickups_never_file_or_count_toward_repeated_failures() {
    let mut conn = hub::open_in_memory().unwrap();
    let t0 = start().now();
    // A future shutdown does not explain an outage before the drain begins.
    plan_shutdown(&mut conn, t0.plus_seconds(5.0 * 3_600.0), t0);
    let mut upkeep = upkeep(vec![action("nightly", Some(60), None)]);
    for at in [t0, t0.plus_seconds(3_600.0)] {
        let runs = pass(&mut upkeep, &mut conn, at);
        assert_eq!(runs.len(), 1);
        let report = upkeep.pass(&mut conn, at.plus_seconds(660.0)).unwrap();
        assert!(report.tickets_filed.is_empty(), "{report:?}");
        let run = action_runs::get(&conn, runs[0]).unwrap().unwrap();
        assert_eq!(run.state, RunState::Failed);
        assert!(
            action_runs::unreported(&conn, at.plus_seconds(660.0))
                .unwrap()
                .is_empty()
        );
    }

    // The machine returns but stops reporting after pickup. Only the second such loss files.
    for (hour, expected) in [(2.0, 0), (3.0, 1)] {
        let at = t0.plus_seconds(hour * 3_600.0);
        assert_eq!(pass(&mut upkeep, &mut conn, at).len(), 1);
        assert_eq!(action_runs::take_orders(&conn, "m1", at).unwrap().len(), 1);
        let report = upkeep.pass(&mut conn, at.plus_seconds(400.0)).unwrap();
        assert_eq!(report.tickets_filed.len(), expected, "{report:?}");
    }
}

/// A run whose machine stops reporting on it, as when its daemon restarts in the middle, files
/// nothing when the run before it succeeded, and the next run's success leaves nothing behind.
#[test]
fn a_run_lost_in_a_daemon_restart_files_nothing() {
    let mut conn = hub::open_in_memory().unwrap();
    let t0 = start().now();
    let mut upkeep = upkeep(vec![action("nightly", Some(60), None)]);
    let first = pass(&mut upkeep, &mut conn, t0);
    finish(&conn, first[0], t0.plus_seconds(10.0));
    let hour = t0.plus_seconds(3_600.0);
    let second = pass(&mut upkeep, &mut conn, hour);
    action_runs::take_orders(&conn, "m1", hour).unwrap();
    // The machine took the run and then went quiet for more than five minutes.
    let report = upkeep.pass(&mut conn, hour.plus_seconds(400.0)).unwrap();
    assert!(report.tickets_filed.is_empty(), "{report:?}");
    let lost = action_runs::get(&conn, second[0]).unwrap().unwrap();
    assert_eq!(lost.state, RunState::Failed);
    assert_eq!(action_runs::loss(&lost), Some(action_runs::Loss::Silent));
    // A command that fails is never lost, and files at once.
    let two = t0.plus_seconds(2.0 * 3_600.0);
    let third = pass(&mut upkeep, &mut conn, two);
    end(&conn, third[0], RunState::Failed, two.plus_seconds(10.0));
    let report = upkeep.pass(&mut conn, two.plus_seconds(20.0)).unwrap();
    assert_eq!(report.tickets_filed.len(), 1, "{report:?}");
}

/// A run that the daemon skipped, because the commit it checked out does not list the action
/// yet, files no ticket, and does not count as the success that would close an open one.
#[test]
fn a_skipped_scheduled_run_files_nothing_and_keeps_a_ticket_open() {
    let mut conn = hub::open_in_memory().unwrap();
    let t0 = start().now();
    let mut upkeep = upkeep(vec![action("nightly", Some(60), None)]);
    let first = pass(&mut upkeep, &mut conn, t0);
    end(&conn, first[0], RunState::Skipped, t0.plus_seconds(10.0));
    let report = upkeep.pass(&mut conn, t0.plus_seconds(20.0)).unwrap();
    assert!(report.tickets_filed.is_empty(), "{report:?}");
    // A real failure an hour later files a ticket; a skipped run after it leaves it open.
    let hour = t0.plus_seconds(3_600.0);
    let second = pass(&mut upkeep, &mut conn, hour);
    end(&conn, second[0], RunState::Failed, hour.plus_seconds(10.0));
    let report = upkeep.pass(&mut conn, hour.plus_seconds(20.0)).unwrap();
    assert_eq!(report.tickets_filed.len(), 1, "{report:?}");
    let id = report.tickets_filed[0].clone();
    let two = t0.plus_seconds(2.0 * 3_600.0);
    let third = pass(&mut upkeep, &mut conn, two);
    end(&conn, third[0], RunState::Skipped, two.plus_seconds(10.0));
    let report = upkeep.pass(&mut conn, two.plus_seconds(3_700.0)).unwrap();
    assert!(report.tickets_filed.is_empty(), "{report:?}");
    assert!(report.tickets_closed.is_empty(), "{report:?}");
    let ticket = tickets::load(&conn, &id).unwrap().unwrap();
    assert_eq!(ticket.status, Status::Open);
}
