//! Failure output belongs to the machine that produced it.
use super::*;

fn scratch_file(text: &str) -> PathBuf {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let path = ignite_core::test_files::temp_dir()
        .join(format!("ignite-tip-output-{}-{n}.txt", std::process::id()));
    std::fs::write(&path, text).unwrap();
    path
}

#[test]
fn a_failure_quotes_the_output_file_this_machine_wrote() {
    let world = World::new();
    let ctx = world.ctx("m-1");
    let tip = commit("cccc000");
    world.land(&tip);
    world.work.set_checks(&tip, vec![check("a", 'a')]);
    world.work.set_outcome(&tip, &name("unit:a"), Outcome::Fail);
    let file = scratch_file("first line\nlast line\n");
    world
        .work
        .set_output(&name("unit:a"), file.to_str().unwrap());

    world.verifier().verify(&ctx, &tip).unwrap();

    assert_eq!(world.hub.regressions()[0].output, "first line\nlast line");
    let _ = std::fs::remove_file(file);
}

#[test]
fn an_empty_output_file_is_replaced_by_its_path() {
    let world = World::new();
    let ctx = world.ctx("m-1");
    let tip = commit("cccc000");
    world.land(&tip);
    world.work.set_checks(&tip, vec![check("a", 'a')]);
    world.work.set_outcome(&tip, &name("unit:a"), Outcome::Fail);
    let file = scratch_file("");
    world
        .work
        .set_output(&name("unit:a"), file.to_str().unwrap());

    world.verifier().verify(&ctx, &tip).unwrap();

    assert_eq!(
        world.hub.regressions()[0].output,
        file.display().to_string()
    );
    let _ = std::fs::remove_file(file);
}

#[test]
fn an_output_path_in_a_cached_result_is_printed_and_not_opened() {
    let world = World::new();
    let ctx = world.ctx("m-1");
    let tip = commit("cccc000");
    world.land(&tip);
    let failing = check("a", 'a');
    world.work.set_checks(&tip, vec![failing.clone()]);
    // A cached failure names a path. On the machine that reads it, that path can be any file.
    let private = scratch_file("contents of a file on this machine");
    world
        .hub
        .store(&[NewResult {
            key: failing.key.clone(),
            outcome: Outcome::Fail,
            machine: MachineId::new("m-1").unwrap(),
            record: RecordId(1),
            output: Some(private.display().to_string()),
            tail: None,
            cost: ignite_core::protocol::hub::ResultCost::default(),
            areas: Vec::new(),
            stage: None,
        }])
        .unwrap();

    // The failure was already run again here once, so it stands.
    let mut verifier = world.verifier();
    verifier
        .rechecked
        .insert((tip.clone(), failing.key.clone()));
    verifier.verify(&ctx, &tip).unwrap();

    assert_eq!(
        world.hub.regressions()[0].output,
        private.display().to_string()
    );
    let _ = std::fs::remove_file(private);
}

#[test]
fn a_cached_failure_with_tail_from_another_machine_quotes_its_output() {
    let world = World::new();
    let ctx = world.ctx("m-1");
    let tip = commit("cccc000");
    world.land(&tip);
    let failing = check("a", 'a');
    world.work.set_checks(&tip, vec![failing.clone()]);
    world
        .hub
        .store(&[NewResult {
            key: failing.key.clone(),
            outcome: Outcome::Fail,
            machine: MachineId::new("m-2").unwrap(),
            record: RecordId(1),
            output: Some("/remote/m-2/output.log".to_owned()),
            tail: Some("assertion failed: scenario diverged".to_owned()),
            cost: ignite_core::protocol::hub::ResultCost::default(),
            areas: Vec::new(),
            stage: None,
        }])
        .unwrap();

    // Hold off recheck so m-1 reports m-2's cached failure directly.
    let mut verifier = world.verifier();
    verifier
        .held_off
        .insert(failing.key.clone(), ctx.clock.now().plus_seconds(60.0));
    verifier.verify(&ctx, &tip).unwrap();

    let report = &world.hub.regressions()[0];
    assert!(
        report
            .output
            .contains("assertion failed: scenario diverged"),
        "expected stored failure tail in regression output, got: {}",
        report.output
    );
    assert!(
        report.output.contains("/remote/m-2/output.log"),
        "expected remote output path in regression output, got: {}",
        report.output
    );
}

#[test]
fn a_cached_portable_failure_is_rerun_at_later_tips_and_another_machine_with_a_different_key_advances_master()
 {
    let world = World::new();
    let cygnus = world.ctx("m-cygnus");
    let jarvis = world.ctx("m-jarvis");
    let tip1 = commit("cccc000");
    let tip2 = commit("dddd000");
    world.land(&tip1);

    let stale = check("a", 'a');
    world.work.set_checks(&tip1, vec![stale.clone()]);
    world.work.set_outcome(&tip1, &stale.check, Outcome::Fail);

    // At tip1, cygnus runs the portable check under its stale key and fails.
    let mut cygnus_verifier = world.verifier();
    assert!(matches!(
        cygnus_verifier.verify(&cygnus, &tip1).unwrap(),
        TipOutcome::Failed { .. }
    ));
    // Simulate cygnus having already rechecked that key during tip1's rounds.
    cygnus_verifier
        .rechecked
        .insert((tip1.clone(), stale.key.clone()));
    world
        .hub
        .store(&[NewResult {
            key: stale.key.clone(),
            outcome: Outcome::Fail,
            machine: cygnus.machine.clone(),
            record: RecordId(1),
            output: Some("/cygnus/output.log".to_owned()),
            tail: Some("stale oracle failure".to_owned()),
            cost: ignite_core::protocol::hub::ResultCost::default(),
            areas: Vec::new(),
            stage: None,
        }])
        .unwrap();

    // At tip2, cygnus still computes the same key. It must re-run at tip2 rather than holding
    // master back from its tip1 cached failure without a re-run.
    world.land(&tip2);
    world.work.set_checks(&tip2, vec![stale.clone()]);
    world.work.set_outcome(&tip2, &stale.check, Outcome::Fail);
    assert!(matches!(
        cygnus_verifier.verify(&cygnus, &tip2).unwrap(),
        TipOutcome::Failed { .. }
    ));
    let ran_at_tip2 =
        world.work.runs().into_iter().any(|(_, at, checks, rerun)| {
            at == tip2 && checks == vec![stale.check.clone()] && rerun
        });
    assert!(
        ran_at_tip2,
        "cygnus must re-run its cached portable failure at tip2 instead of reusing tip1's failure"
    );

    // At the same commit tip2, jarvis computes a different key for the same portable check and
    // passes; jarvis advances master.
    let fresh = check("a", 'b');
    world.work.set_checks(&tip2, vec![fresh.clone()]);
    world.work.set_outcome(&tip2, &fresh.check, Outcome::Pass);
    assert_eq!(
        world.verifier().verify(&jarvis, &tip2).unwrap(),
        TipOutcome::Verified
    );
    assert_eq!(world.master(), tip2);
}

/// Verifies a tip whose only check waits on the product `rust-tests`, whose build left `text`,
/// and returns the output of each report the hub got.
fn reports_of_failed_build(text: &str) -> Vec<String> {
    let world = World::new();
    let ctx = world.ctx("m-1");
    let tip = commit("cccc000");
    world.land(&tip);
    world.work.set_checks(&tip, vec![check("a", 'a')]);
    let waiting = name("unit:a");
    world.work.set_outcome(&tip, &waiting, Outcome::Incomplete);
    let product = "rust-tests".to_owned();
    (world.work.unbuilt.lock().unwrap()).insert(waiting.clone(), product);
    let file = scratch_file(text);
    world.work.set_output(&waiting, file.to_str().unwrap());

    let outcome = world.verifier().verify(&ctx, &tip).unwrap();

    assert!(matches!(outcome, TipOutcome::Waiting { .. }), "{outcome:?}");
    let _ = std::fs::remove_file(file);
    let reports = world.hub.incomplete_reports();
    reports.into_iter().map(|report| report.output).collect()
}

/// Three workers in a row were given a "Build fails" ticket for a build one machine never
/// started, and each found that the product builds.
#[test]
fn a_build_the_machine_did_not_start_is_not_reported_as_failing() {
    let stopped = format!("{}stopped waiting to build", crate::build::NOT_STARTED);
    assert_eq!(reports_of_failed_build(&stopped), Vec::<String>::new());

    let reports = reports_of_failed_build("error[E0308]: mismatched types\n");
    assert_eq!(reports.len(), 1);
    assert!(reports[0].contains("error[E0308]"), "{}", reports[0]);
}
