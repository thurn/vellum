//! A verdict reused after `ignite sync` rebased the branch without changing the change: the
//! gate does not run again, and the replay past the verdict's own base runs the build families.

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::time::Duration;

use ignite_core::ids::TreeId;
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::traits::Clock;

use super::{World, base_of, in_verdict_mode, world, world_with_checks};
use crate::land::SyncVerb;
use crate::land::tests::watch::in_activity;
use crate::server::Verb;
use crate::steps;

/// A ticket that changed `a.txt`, with the build family `unit` and `recheck_builds` on, whose
/// first landing ran the gate, stored its verdict and was then refused at the push.
fn gated_then_refused() -> World {
    let mut world = in_verdict_mode(world());
    world.ctx.config.land.recheck_builds = true;
    world.gate.builds.lock().unwrap().push("unit");
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world.git.push_refused.store(true, Ordering::SeqCst);
    let refused = world.land_as("tree-01", "local_a");
    assert_ne!(refused.exit, Exit::Success, "{}", refused.text);
    assert_eq!(
        world.gate.judged.lock().unwrap().len(),
        1,
        "{}",
        refused.text
    );
    world.git.push_refused.store(false, Ordering::SeqCst);
    world
}

fn sync(world: &World) -> Reply {
    let req = world.request("sync", "tree-01", "local_a", &[]);
    let mut ctx = world.ctx.clone();
    ctx.session.clone_from(&req.session);
    ctx.tree = Some(TreeId::new("tree-01").unwrap());
    SyncVerb {
        landing: world.landing.clone(),
    }
    .run(&ctx, &req)
}

#[test]
fn a_verdict_survives_a_rebase_over_commits_that_touch_none_of_the_change() {
    let world = gated_then_refused();
    let gated_base = base_of(&world);
    let gates = world.gate.judged.lock().unwrap().len();
    world.git.land_other(&[("b.txt", "an unrelated edit")]);
    assert_eq!(sync(&world).exit, Exit::Success);
    assert_ne!(base_of(&world), gated_base);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(
        world.gate.judged.lock().unwrap().len(),
        gates,
        "{}",
        reply.text
    );
    assert!(
        reply.text.contains("before the branch was rebased"),
        "{}",
        reply.text
    );
    // The change was never compiled with `b.txt`'s edit, so the build family ran on the replay.
    let runs = world.gate.checks_runs.lock().unwrap();
    assert!(
        runs.iter()
            .any(|(_, checks)| checks.iter().any(|c| c == "unit:both")),
        "{runs:?}"
    );
    assert_eq!(world.landings()[0].work.gated_base, Some(gated_base));
}

#[test]
fn a_rebase_over_a_commit_that_touches_the_change_runs_the_gate_again() {
    let world = gated_then_refused();
    let gates = world.gate.judged.lock().unwrap().len();
    world
        .git
        .land_other(&[("a.txt", "mine"), ("b.txt", "an unrelated edit")]);
    world.git.land_other(&[("a.txt", "theirs")]);
    let synced = sync(&world);
    assert_eq!(synced.exit, Exit::Success, "{}", synced.text);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(
        world.gate.judged.lock().unwrap().len(),
        gates + 1,
        "{}",
        reply.text
    );
    assert!(
        reply.text.contains("stored for this tree"),
        "{}",
        reply.text
    );
}

/// A ticket that changed `a.txt` and `notes.md`, whose gate passed before the push was refused.
/// `unit` and `engine` read `a.txt`, `engine` also reads `b.txt`, and `docs` reads `notes.md`.
/// Then another landing changed `landed`, and the worker rebased, which left the change as
/// `resolved`.
fn resolved_after_a_gate(landed: &[(&str, &str)], resolved: &[(&str, &str)]) -> World {
    let mut world = in_verdict_mode(world_with_checks(vec![
        ("unit:a", vec!["a.txt"]),
        ("engine:both", vec!["a.txt", "b.txt"]),
        ("docs:notes", vec!["notes.md"]),
    ]));
    world.ctx.config.land.recheck_builds = true;
    world.gate.builds.lock().unwrap().push("unit");
    let mine = [("a.txt", "mine"), ("notes.md", "mine")];
    world.hold("tree-01", "t.1", "local_a", &mine);
    world.git.push_refused.store(true, Ordering::SeqCst);
    let refused = world.land_as("tree-01", "local_a");
    assert_ne!(refused.exit, Exit::Success, "{}", refused.text);
    world.git.push_refused.store(false, Ordering::SeqCst);
    world.git.land_other(landed);
    world.hold("tree-01", "t.1", "local_a", resolved);
    world
}

/// The families each gate judged, in order.
pub(super) fn judged(world: &World) -> Vec<Vec<String>> {
    let judged = world.gate.judged.lock().unwrap();
    judged
        .iter()
        .map(|(_, families)| families.clone())
        .collect()
}

#[test]
fn a_resolved_conflict_is_judged_only_by_the_families_that_read_it() {
    // `b.txt`, which `engine` reads, moved too. A replay of the passed change onto that commit
    // would not run `engine` either, because it builds nothing.
    let world = resolved_after_a_gate(
        &[("notes.md", "theirs"), ("b.txt", "theirs")],
        &[("a.txt", "mine"), ("notes.md", "both")],
    );

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(judged(&world).last().unwrap(), &["docs"], "{}", reply.text);
}

#[test]
fn a_build_family_is_judged_again_on_what_landed_since() {
    // Two changes to `a.txt` that merge by themselves can still not compile together.
    let world = resolved_after_a_gate(
        &[("notes.md", "theirs"), ("a.txt", "mine")],
        &[("a.txt", "mine"), ("notes.md", "both")],
    );

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(judged(&world).last().unwrap(), &["unit", "docs"]);
}

#[test]
fn a_change_reworked_in_a_file_every_family_reads_is_judged_whole() {
    let world = resolved_after_a_gate(
        &[("a.txt", "theirs")],
        &[("a.txt", "both"), ("notes.md", "both")],
    );

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(judged(&world).last().unwrap(), &["unit", "engine", "docs"]);
}

/// Each rebase could otherwise carry a family one base further from the one it was judged on.
#[test]
fn a_family_is_not_carried_past_the_age_limit_of_the_base_it_was_judged_on() {
    let world = resolved_after_a_gate(
        &[("notes.md", "theirs")],
        &[("a.txt", "mine"), ("notes.md", "both")],
    );
    world.git.push_refused.store(true, Ordering::SeqCst);
    world.land_as("tree-01", "local_a");
    world.git.push_refused.store(false, Ordering::SeqCst);
    assert_eq!(judged(&world).last().unwrap(), &["docs"]);
    let first = world.git.repo.lock().unwrap().history[0].clone();
    let limit = world.ctx.config.land.max_base_age_hours;
    let long_ago = world.clock.now().plus_seconds(-(limit + 1.0) * 3600.0);
    world
        .git
        .repo
        .lock()
        .unwrap()
        .committed
        .insert(first, long_ago);
    world.git.land_other(&[("notes.md", "again")]);
    let again = [("a.txt", "mine"), ("notes.md", "all")];
    world.hold("tree-01", "t.1", "local_a", &again);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(judged(&world).last().unwrap(), &["unit", "engine", "docs"]);
}

/// The gate of a change to `a.txt` and `notes.md` finds `docs` broken, as `mine` breaks it, and
/// `unit` and `engine` pass. Then `landed` lands and the worker leaves the change as `fixed`.
fn fixed_after_a_refused_gate(landed: &[(&str, &str)], fixed: &[(&str, &str)]) -> World {
    let mut world = in_verdict_mode(world_with_checks(vec![
        ("unit:a", vec!["a.txt"]),
        ("engine:both", vec!["a.txt", "b.txt"]),
        ("docs:notes", vec!["notes.md"]),
    ]));
    world.ctx.config.land.recheck_builds = true;
    world.gate.builds.lock().unwrap().push("unit");
    let broken = ("docs:notes", "notes.md", "mine");
    world.gate.broken_by.lock().unwrap().push(broken);
    let mine = [("a.txt", "mine"), ("notes.md", "mine")];
    world.hold("tree-01", "t.1", "local_a", &mine);
    let refused = world.land_as("tree-01", "local_a");
    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    world.git.land_other(landed);
    world.hold("tree-01", "t.1", "local_a", fixed);
    world
}

#[test]
fn families_that_passed_in_a_refused_gate_are_not_judged_again_after_a_rebase() {
    let world = fixed_after_a_refused_gate(
        &[("b.txt", "theirs")],
        &[("a.txt", "mine"), ("notes.md", "fixed")],
    );

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(judged(&world).last().unwrap(), &["docs"], "{}", reply.text);
}

/// The refused gate vouches for no family that reads what the worker changed since, and never
/// for the one that failed, even when its files are as they were.
#[test]
fn a_refused_gate_carries_neither_its_failure_nor_a_family_the_fix_touches() {
    let world = fixed_after_a_refused_gate(
        &[("b.txt", "theirs")],
        &[("a.txt", "fixed"), ("notes.md", "mine")],
    );

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    let gates = judged(&world);
    let whole = gates.iter().filter(|gate| gate.len() == 3).count();
    assert_eq!(whole, 2, "{gates:?}");
}

/// A second landing meets a conflict while its gate runs and ends early. What its gate had is
/// kept, so the third judges only the family that reads the file whose conflict was resolved.
#[test]
fn a_gate_that_a_conflict_ends_keeps_the_families_it_had() {
    let world = fixed_after_a_refused_gate(
        &[("b.txt", "theirs")],
        &[("a.txt", "mine"), ("notes.md", "fixed")],
    );
    let git = world.git.clone();
    world.queue_hook(move || {
        git.land_other(&[("notes.md", "theirs")]);
        let conflict = (
            PathBuf::from("/ignite-test-trees/tree-01"),
            vec!["notes.md".to_owned()],
        );
        git.repo.lock().unwrap().conflicts.extend([conflict]);
        let activity = steps::current().expect("the landing's activity");
        // Only a hang ends this wait without a stop.
        activity.wait_stop_requested(Duration::from_secs(120));
    });
    let (_, ended) = in_activity(|| world.land_as("tree-01", "local_a"));
    assert_eq!(ended.exit, Exit::Conflict, "{}", ended.text);
    world.git.repo.lock().unwrap().conflicts.clear();
    let resolved = [("a.txt", "mine"), ("notes.md", "resolved")];
    world.hold("tree-01", "t.1", "local_a", &resolved);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let gates = judged(&world);
    assert_eq!(gates[gates.len() - 2..], [["docs"], ["docs"]], "{gates:?}");
}

/// Each call to the fake gate's baseline runner counts, even if its result cache can answer.
fn comparisons(world: &World) -> usize {
    world.gate.checks_runs.lock().unwrap().len()
}

fn breaks_two_checks() -> World {
    let world = in_verdict_mode(world_with_checks(vec![
        ("unit:a", vec!["a.txt"]),
        ("unit:both", vec!["a.txt", "b.txt"]),
    ]));
    world
        .gate
        .broken_by
        .lock()
        .unwrap()
        .extend([("unit:a", "a.txt", "bad"), ("unit:both", "a.txt", "bad")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "bad")]);
    world
}

fn refuse(world: &World) -> Reply {
    let reply = world.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    reply
}

#[test]
fn landing_retry_reuses_a_complete_comparison_at_the_same_base() {
    let world = breaks_two_checks();
    let first = refuse(&world);
    assert_eq!(comparisons(&world), 1);

    let retry = refuse(&world);

    assert_eq!(comparisons(&world), 1, "{}", retry.text);
    assert!(
        first.text.contains("the failure is this change's"),
        "{}",
        first.text
    );
    assert!(
        retry.text.contains("the failure is this change's"),
        "{}",
        retry.text
    );
    for reply in [first, retry] {
        let account = &reply.json.unwrap()["landing"];
        assert_eq!(account["passes"].as_array().unwrap().len(), 1);
    }
    assert!(world.git.pushes().is_empty());
}

#[test]
fn landing_retry_reuses_a_comparison_after_an_unrelated_baseline_change() {
    let world = breaks_two_checks();
    refuse(&world);
    // This edit changes the base but neither failing check's inputs.
    world.git.land_other(&[("c.txt", "new baseline")]);
    let synced = sync(&world);
    assert_eq!(synced.exit, Exit::Success, "{}", synced.text);

    refuse(&world);

    assert_eq!(comparisons(&world), 1);
}

#[test]
fn landing_retry_compares_again_when_a_failure_has_new_inputs() {
    let world = breaks_two_checks();
    refuse(&world);
    world.hold(
        "tree-01",
        "t.1",
        "local_a",
        &[("a.txt", "bad"), ("b.txt", "changed with the patch")],
    );

    refuse(&world);

    assert_eq!(comparisons(&world), 2);
}

#[test]
fn landing_retry_compares_again_when_one_check_had_no_conclusive_result() {
    let world = breaks_two_checks();
    world
        .gate
        .incomplete_by
        .lock()
        .unwrap()
        .push(("unit:both", "a.txt", "a"));
    let first = refuse(&world);
    assert!(
        first
            .text
            .contains("unit:both has no conclusive result at the base"),
        "{}",
        first.text
    );
    assert_eq!(comparisons(&world), 1);
    world.gate.incomplete_by.lock().unwrap().clear();

    let retry = refuse(&world);

    assert_eq!(comparisons(&world), 2, "{}", retry.text);
    let json = retry.json.unwrap();
    let baseline = json["base"].as_str().unwrap();
    assert!(baseline.contains("unit:a, unit:both"), "{baseline}");
    assert!(
        baseline.contains("the failure is this change's"),
        "{baseline}"
    );
}

#[test]
fn landing_retry_attributes_a_saved_failure_again() {
    use ignite_core::protocol::hub::BaselineResolution;

    let world = super::broken_b();
    world.git.land_other(&[("b.txt", "broken")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    *world.hub.cloud_baselines.lock().unwrap() = Some(
        ["Tfirst", "Tsecond"]
            .map(|name| BaselineResolution::Verification {
                ticket: name.parse().unwrap(),
            })
            .into(),
    );

    let first = refuse(&world);
    let retry = refuse(&world);

    assert_eq!(comparisons(&world), 1, "{}", retry.text);
    assert!(first.text.contains("Tfirst"), "{}", first.text);
    assert!(retry.text.contains("Tsecond"), "{}", retry.text);
    let reports = world.hub.baseline_reports.lock().unwrap();
    assert_eq!(reports.len(), 2);
    assert_eq!(reports[0].key, reports[1].key);
    assert_eq!(reports[0].candidate_hash, reports[1].candidate_hash);
}

#[test]
fn landing_retry_compares_a_failed_replay_without_running_its_baseline_again() {
    let mut world = in_verdict_mode(world());
    world.ctx.config.land.recheck_on_overlap = vec!["unit:both".parse().unwrap()];
    world
        .gate
        .broken_by
        .lock()
        .unwrap()
        .push(("unit:both", "a.txt", "both"));
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    super::store_verdict(&world, &base_of(&world));
    world.git.land_other(&[("a.txt", "theirs")]);
    let merged = super::super::fakes::edits(&[("a.txt", "both")]);
    world.git.repo.lock().unwrap().replay_merges = [merged.clone(), merged].into();

    let first = refuse(&world);
    assert_eq!(comparisons(&world), 2, "{}", first.text);
    let retry = refuse(&world);

    assert_eq!(comparisons(&world), 3, "{}", retry.text);
    for reply in [first, retry] {
        let account = &reply.json.unwrap()["landing"];
        assert_eq!(account["passes"].as_array().unwrap().len(), 1);
    }
    assert!(world.git.pushes().is_empty());
}
