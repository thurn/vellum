//! A verb process's command waits for cores without the build outputs the process has locked.

use ignite_core::protocol::host::Outputs;

use super::*;

/// `call`, saying what the verb process did with its outputs.
fn with(call: &Run, outputs: Outputs) -> Run {
    Run {
        outputs: Some(outputs),
        ..call.clone()
    }
}

/// Repeats `call` until the answer is not `waiting`.
fn answer(daemon: &Daemon, call: &Run) -> RunReply {
    loop {
        match send(&daemon.registry, call).unwrap() {
            RunReply::Waiting { .. } => {}
            reply => return reply,
        }
    }
}

fn pages(call: &Run) -> GrantRequest {
    grant_request(&CommandSpec::from(call.spec.clone()))
}

#[test]
fn a_run_starts_only_once_its_process_has_its_outputs_back() {
    let (db, runs) = (database(), runs_folder("handoff"));
    let call = run_call(&running(&db, "L-1"), 1, T0);
    let scheduler = scheduler();
    let holder = scheduler.acquire(&pages(&call));
    let daemon = daemon(&db, &runs, Some(scheduler.clone()));
    let lends = |reply: &RunReply| matches!(reply, RunReply::Lend { .. });
    let (held, lent) = (with(&call, Outputs::Held), with(&call, Outputs::Lent));

    assert!(lends(&answer(&daemon, &held)));
    // The connection that carried the answer may be cut, so it stays until it was heard.
    assert!(lends(&answer(&daemon, &held)));
    let reply = send(&daemon.registry, &lent).unwrap();
    assert!(matches!(reply, RunReply::Waiting { .. }), "{reply:?}");
    scheduler.release(&holder);
    assert_eq!(answer(&daemon, &lent), RunReply::Granted);
    assert_eq!(answer(&daemon, &lent), RunReply::Granted);
    assert_eq!(daemon.starter.begun(), 0);

    // Another command uses the outputs, so the cores go to whoever wants them meanwhile.
    send(&daemon.registry, &with(&call, Outputs::Busy)).unwrap();
    let other = scheduler.acquire(&pages(&call));
    assert_eq!(daemon.starter.begun(), 0);

    assert!(lends(&answer(&daemon, &held)));
    send(&daemon.registry, &lent).unwrap();
    scheduler.release(&other);
    assert_eq!(answer(&daemon, &lent), RunReply::Granted);
    let run = started(answer(&daemon, &held));
    assert_eq!(started(answer(&daemon, &held)), run);
    assert_eq!(daemon.starter.begun(), 1);
    let _ = fs::remove_dir_all(&runs);
}

/// A daemon that restarts finds the outputs already lent. Free cores must not start the command
/// before its process has them back.
#[test]
fn a_restarted_daemon_asks_for_lent_outputs_before_it_starts_the_command() {
    let (db, runs) = (database(), runs_folder("handoff-restart"));
    let call = run_call(&running(&db, "L-1"), 1, T0);
    let daemon = daemon(&db, &runs, Some(scheduler()));
    let lent = with(&call, Outputs::Lent);
    assert_eq!(answer(&daemon, &lent), RunReply::Granted);
    assert_eq!(daemon.starter.begun(), 0);
    started(answer(&daemon, &with(&call, Outputs::Held)));
    assert_eq!(daemon.starter.begun(), 1);
    let _ = fs::remove_dir_all(&runs);
}

#[test]
fn a_stopped_verb_process_gives_back_the_cores_it_was_offered() {
    let (db, runs) = (database(), runs_folder("handoff-stop"));
    let handle = running(&db, "L-1");
    let call = run_call(&handle, 1, T0);
    let scheduler = scheduler();
    let holder = scheduler.acquire(&pages(&call));
    let daemon = daemon(&db, &runs, Some(scheduler.clone()));
    let lent = with(&call, Outputs::Lent);
    answer(&daemon, &with(&call, Outputs::Held));
    send(&daemon.registry, &lent).unwrap();
    scheduler.release(&holder);
    assert_eq!(answer(&daemon, &lent), RunReply::Granted);
    let activity = daemon.steps.by_handle(&handle).unwrap();
    activity.request_stop().unwrap();
    scheduler.acquire(&pages(&call));
    assert_eq!(daemon.starter.begun(), 0);
    let _ = fs::remove_dir_all(&runs);
}
