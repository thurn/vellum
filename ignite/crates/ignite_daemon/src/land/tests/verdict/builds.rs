//! `[land] recheck_builds`: a replay past commits landed since the gated base runs the build
//! families the gate judged again, so two changes that each compile alone but not together are
//! refused before they reach staging. Only the checks whose inputs both the change and the
//! commits since touch run: in these worlds `a.txt` stands for a crate whose API the change
//! edits, `b.txt` for a crate that depends on it, so `unit:both` is that crate's check, and
//! `c.txt` for an unrelated crate.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use ignite_core::protocol::client::Exit;
use ignite_core::traits::Hub;

use super::super::watch::in_activity;
use super::turn::{LONG_S, SHORT_S};
use super::{World, base_of, in_verdict_mode, store_verdict, world};

use crate::steps;

/// The ticket's edit: as when a function gains an argument.
const NEW_SIGNATURE: &str = "fn with_commanders(a, b, c, d, e)";
/// What another landing adds meanwhile in a file the ticket never touched: a call with the old
/// arguments.
const OLD_CALL: &str = "with_commanders(a, b, c, d)";

/// A ticket that changed `a.txt` and holds a stored verdict on its base, the build family
/// `unit`, and `recheck_builds` on.
fn gated_ticket() -> World {
    let mut world = in_verdict_mode(world());
    world.ctx.config.land.recheck_builds = true;
    world.gate.builds.lock().unwrap().push("unit");
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", NEW_SIGNATURE)]);
    store_verdict(&world, &base_of(&world));
    world
}

/// `unit:both` reads both files and does not compile where they hold `files`.
fn does_not_compile_with(world: &World, files: Vec<(&'static str, &'static str)>) {
    world
        .gate
        .unbuildable_with
        .lock()
        .unwrap()
        .push(("unit:both", files));
}

#[test]
fn a_replay_onto_a_commit_that_breaks_its_build_is_refused() {
    // The shape of the 2026-12-10 incident: the change gave a function a new argument, and a
    // commit since added a call with the old arguments in a crate that depends on it.
    let world = gated_ticket();
    world.git.land_other(&[("b.txt", OLD_CALL)]);
    does_not_compile_with(&world, vec![("a.txt", NEW_SIGNATURE), ("b.txt", OLD_CALL)]);
    let tip = world.git.tip_now();

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    // The verdict was reused: no gate ran, only the replay's build check that both sides touch
    // and the comparison.
    assert!(world.gate.judged.lock().unwrap().is_empty());
    assert_eq!(world.gate.checks_runs.lock().unwrap()[0].1, ["unit:both"]);
    let failures = &reply.json.as_ref().unwrap()["failures"];
    assert_eq!(failures.as_array().unwrap().len(), 1, "{}", reply.text);
    assert_eq!(failures[0]["check"], "unit:both");
    assert!(reply.text.contains("passes on staging"), "{}", reply.text);
    assert!(reply.text.contains("does not compile"), "{}", reply.text);
    assert_eq!(world.git.tip_now(), tip);
    assert!(world.git.pushes().is_empty());
    assert!(world.landings().is_empty());
}

#[test]
fn a_replay_that_still_compiles_lands_and_one_onto_its_base_runs_nothing() {
    for moved in [false, true] {
        let world = gated_ticket();
        if moved {
            world.git.land_other(&[("b.txt", "an unrelated edit")]);
        }

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert_eq!(world.git.pushes().len(), 1);
        let runs = world.gate.checks_runs.lock().unwrap();
        if moved {
            assert!(
                reply
                    .text
                    .contains("the unit checks the change and staging both touch passed"),
                "{}",
                reply.text
            );
            assert_eq!(runs.len(), 1);
            assert_eq!(runs[0].1, ["unit:both"]);
        } else {
            assert!(runs.is_empty(), "{runs:?}");
        }
    }
}

#[test]
fn a_replay_over_commits_that_touch_none_of_the_changes_inputs_runs_no_build_check() {
    let world = gated_ticket();
    // A commit since edits only an unrelated crate's file, and one adds a file no check reads.
    world.git.land_other(&[("c.txt", "an unrelated edit")]);
    world.git.land_other(&[("d.txt", "read by nothing")]);
    // Were `unit:c` run on the replay, it would not compile.
    world
        .gate
        .unbuildable_with
        .lock()
        .unwrap()
        .push(("unit:c", vec![("c.txt", "an unrelated edit")]));

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(world.git.pushes().len(), 1);
    let runs = world.gate.checks_runs.lock().unwrap();
    assert!(runs.iter().all(|(_, ran)| ran.is_empty()), "{runs:?}");
}

#[test]
fn a_replay_with_a_failed_lint_build_is_refused_when_staging_only_fails_the_lint() {
    let world = gated_ticket();
    world.git.land_other(&[("b.txt", OLD_CALL)]);
    world
        .gate
        .broken_by
        .lock()
        .unwrap()
        .push(("unit:both", "b.txt", OLD_CALL));
    does_not_compile_with(&world, vec![("a.txt", NEW_SIGNATURE), ("b.txt", OLD_CALL)]);
    let tip = world.git.tip_now();

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(reply.text.contains("does not compile"), "{}", reply.text);
    assert_eq!(world.git.tip_now(), tip);
    assert!(world.git.pushes().is_empty());
}

#[test]
fn a_replay_lands_when_staging_does_not_compile_either() {
    let world = gated_ticket();
    world.git.land_other(&[("b.txt", OLD_CALL)]);
    does_not_compile_with(&world, vec![("b.txt", OLD_CALL)]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply.text.contains("unit:both does not compile on staging"),
        "{}",
        reply.text
    );
    assert_eq!(world.git.pushes().len(), 1);
}

#[test]
fn without_the_setting_a_replay_compiles_nothing() {
    let mut world = gated_ticket();
    world.ctx.config.land.recheck_builds = false;
    world.git.land_other(&[("b.txt", OLD_CALL)]);
    does_not_compile_with(&world, vec![("a.txt", NEW_SIGNATURE), ("b.txt", OLD_CALL)]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(world.gate.checks_runs.lock().unwrap().is_empty());
}

/// With `recheck_shared_packages`, a replay over a commit that edits the change's own package is
/// refused when the two do not compile together, and one over any other commit runs nothing.
#[test]
fn a_replay_compiles_a_package_that_both_sides_edit() {
    for (landed, refused) in [("text/modify.rs", true), ("rules/lib.rs", false)] {
        let mut world = in_verdict_mode(super::super::world_with_checks(vec![(
            "unit:text",
            vec!["text/lead.rs", "text/modify.rs", "rules/lib.rs"],
        )]));
        world.ctx.config.land.recheck_shared_packages = vec!["unit".to_owned()];
        world.gate.builds.lock().unwrap().push("unit");
        let manifests = [
            ("text/Cargo.toml", "[package]"),
            ("rules/Cargo.toml", "[package]"),
        ];
        world.git.land_other(&manifests);
        for blob in super::super::repo::edits(&manifests).into_values() {
            let text = "[package]".to_owned();
            world.git.texts.lock().unwrap().insert(blob, text);
        }
        world.hold(
            "tree-01",
            "t.1",
            "local_a",
            &[("text/lead.rs", NEW_SIGNATURE)],
        );
        store_verdict(&world, &base_of(&world));
        world.git.land_other(&[(landed, OLD_CALL)]);
        world.gate.unbuildable_with.lock().unwrap().push((
            "unit:text",
            vec![("text/lead.rs", NEW_SIGNATURE), (landed, OLD_CALL)],
        ));

        let reply = world.land_as("tree-01", "local_a");

        if refused {
            assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
            assert_eq!(
                reply.json.as_ref().unwrap()["failures"][0]["check"],
                "unit:text"
            );
            assert!(world.git.pushes().is_empty());
        } else {
            assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
            assert!(world.gate.checks_runs.lock().unwrap().is_empty());
        }
    }
}

fn enable_candidate(world: &mut World) {
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.candidate.revert_first = true;
    world
        .hub
        .hub
        .insert_ticket(super::ticket_titled("t.1", "A change"));
}

#[test]
fn a_verdict_expires_after_two_hours() {
    for (age, reused) in [(7199.0, true), (7200.0, false)] {
        let world = gated_ticket();
        world.clock.advance(age);
        let reply = world.land_as("tree-01", "local_a");
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert_eq!(
            world.gate.judged.lock().unwrap().is_empty(),
            reused,
            "{}",
            reply.text
        );
    }
}

#[test]
fn a_new_base_rechecks_a_previously_verified_build() {
    let mut world = gated_ticket();
    world.ctx.config.gate.zero_extra_builds = true;
    store_verdict(&world, &base_of(&world));
    enable_candidate(&mut world);
    world.git.land_other(&[("b.txt", OLD_CALL)]);
    does_not_compile_with(&world, vec![("b.txt", OLD_CALL)]);
    let reply = world.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(world.gate.judged.lock().unwrap().is_empty());
    assert!(
        world
            .gate
            .checks_runs
            .lock()
            .unwrap()
            .iter()
            .any(|(_, names)| names.iter().any(|n| n == "unit:both"))
    );
    assert!(world.git.repo.lock().unwrap().branch_pushes.is_empty());
}

#[test]
fn a_reverted_ticket_cannot_reuse_its_verdict_or_skip_a_missing_check() {
    for verdict in [false, true] {
        let mut world = if verdict {
            in_verdict_mode(world())
        } else {
            world()
        };
        enable_candidate(&mut world);
        let mut detail = super::ticket_titled("t.1", "Fix the thing");
        detail.ticket.metadata.insert(
            "reverted".into(),
            serde_json::json!({"revert":"ffff000","checks":["missing:repair"]}),
        );
        world.hub.hub.insert_ticket(detail);
        world.hold("tree-01", "t.1", "local_a", &[("a.txt", NEW_SIGNATURE)]);
        store_verdict(&world, &base_of(&world));
        let reply = world.land_as("tree-01", "local_a");
        assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
        assert!(reply.text.contains("missing:repair"));
        assert!(world.git.pushes().is_empty());
    }
}

/// The lease and the incident query both use the real paths of the replay.
fn blocked_world(verdict: bool, broken: bool) -> World {
    use ignite_core::config::Os;
    use ignite_core::tipround::shared::{Command, Obstacle, Policy};
    use ignite_core::traits::Clock;
    use ignite_store::hub::candidate_round;
    let mut w = if verdict {
        in_verdict_mode(world())
    } else {
        world()
    };
    enable_candidate(&mut w);
    let master = w.git.tip_now();
    w.git.land_other(&[("other", "pending")]);
    let tip = w.git.tip_now();
    w.git
        .repo
        .lock()
        .unwrap()
        .other_tips
        .insert("master".into(), master.clone());
    w.ctx
        .config
        .candidate
        .canonical_hosts
        .insert(Os::Linux, "local".into());
    w.ctx.config.candidate.landings = 1;
    w.enable_regression_routes();
    let now = w.clock.now();
    {
        let mut store = w.hub.regression_db.lock().unwrap();
        let db = store.as_mut().unwrap();
        candidate_round::publish(db, &Policy::from_config(&w.ctx.config)).unwrap();
        candidate_round::accept(db, &tip, now, false).unwrap();
        db.execute_batch(
            "INSERT INTO tickets(id,title,created_at,created_by,updated_at,version)
               VALUES ('t.2','Repair','now','agent','now',1);
             INSERT INTO regressions(check_name,ticket,first_bad,last_good,state)
               VALUES('unit:a','t.2','bbbb','aaaa','open');",
        )
        .unwrap();
        let poll = Command::Poll {
            master,
            staging: tip.clone(),
            history: vec![tip.clone()],
            platform: Os::Linux,
            built: None,
            revert: false,
        };
        assert_eq!(
            candidate_round::apply(db, &poll, now).unwrap().selected,
            Some(tip.clone())
        );
        candidate_round::apply(
            db,
            &Command::Blocked {
                commit: tip,
                platform: Os::Linux,
                broken_build: broken,
                omitted: 0,
                obstacles: vec![Obstacle {
                    check: "unit:a".parse().unwrap(),
                    cause: "failed".into(),
                    inputs: vec!["a.txt".into()],
                    broken_build: broken,
                    infrastructure: false,
                    repair: None,
                }],
            },
            now,
        )
        .unwrap();
    }
    w
}

#[test]
fn candidate_recovery_holds_only_conflicting_inputs_under_both_leases() {
    for verdict in [true, false] {
        for (broken, delay) in [(true, 45.0 * 60.0), (false, 4.0 * 3600.0)] {
            for (path, late, refused) in [
                ("a.txt", false, false),
                ("a.txt", true, true),
                ("b.txt", true, false),
            ] {
                let w = blocked_world(verdict, broken);
                w.hold("tree-01", "t.1", "local_a", &[(path, "edited")]);
                w.clock
                    .advance(if late { delay + 1.0 } else { delay - 1.0 });
                let reply = w.land_as("tree-01", "local_a");
                if refused {
                    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
                    assert!(reply.text.contains("unit:a"), "{}", reply.text);
                    assert!(reply.text.contains("t.2"), "{}", reply.text);
                    assert!(w.git.pushes().is_empty());
                } else {
                    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
                }
            }
        }
    }
}

#[test]
fn candidate_recovery_allows_the_repair_and_stops_holding_a_promoted_prefix() {
    for repair in [true, false] {
        let w = blocked_world(true, false);
        w.clock.advance(15000.0);
        let id = if repair { "t.2" } else { "t.1" };
        w.hub.hub.insert_ticket(super::ticket_titled(id, "Fix it"));
        if !repair {
            let tip = w.git.tip_now();
            w.git
                .repo
                .lock()
                .unwrap()
                .other_tips
                .insert("master".into(), tip);
        }
        w.hold("tree-01", id, "local_a", &[("a.txt", "edited")]);
        let reply = w.land_as("tree-01", "local_a");
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    }
}

#[test]
fn replay_does_not_compile_a_deferred_client() {
    for moved in [false, true] {
        let mut world = gated_ticket();
        enable_candidate(&mut world);
        world.ctx.config.gate.zero_extra_builds = true;
        world.gate.builds.lock().unwrap().push("client");
        store_verdict(&world, &base_of(&world));
        let key = super::key_now(&world, &base_of(&world));
        let mut verdict = world.hub.verdict(&key).unwrap().unwrap();
        verdict.families.push("client".to_owned());
        verdict.deferred_builds.push("client".to_owned());
        verdict.displaced_catches = vec!["client:smoke".parse().unwrap()];
        world.hub.store_verdict(&verdict).unwrap();
        if moved {
            world.git.land_other(&[("b.txt", "independent")]);
        }
        let reply = world.land_as("tree-01", "local_a");
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert!(world.gate.judged.lock().unwrap().is_empty());
        assert!(world.git.repo.lock().unwrap().branch_pushes.is_empty());
        assert_eq!(
            world.landings()[0].work.displaced_catches,
            verdict.displaced_catches
        );
        let runs = world.gate.checks_runs.lock().unwrap();
        if moved {
            assert_eq!(runs.len(), 1);
            assert_eq!(runs[0].1, ["unit:both"]);
        } else {
            assert!(runs.is_empty());
        }
    }
}

#[test]
fn a_replay_that_breaks_a_check_the_change_names_is_refused_without_the_build_setting() {
    // Two changes to one program each passed on their own base, and its tests fail on both
    // together. `unit` compiles nothing, so only the names in its manifest send it to a replay.
    let mut world = gated_ticket();
    world.ctx.config.land.recheck_builds = false;
    world.gate.builds.lock().unwrap().clear();
    world.gate.replayed.lock().unwrap().push("unit");
    world.git.land_other(&[("b.txt", OLD_CALL)]);
    does_not_compile_with(&world, vec![("a.txt", NEW_SIGNATURE), ("b.txt", OLD_CALL)]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert_eq!(world.gate.checks_runs.lock().unwrap()[0].1, ["unit:both"]);
    assert!(world.git.pushes().is_empty());
}

/// The checks each recheck ran.
fn rechecks(world: &World) -> Vec<Vec<String>> {
    let runs = world.gate.checks_runs.lock().unwrap();
    runs.iter().map(|(_, ran)| ran.clone()).collect()
}

/// During each of the first `passes` rechecks another machine lands an edit of `path`, after
/// which the recheck goes on for `seconds`. With `waits`, for each pass, it then waits to be
/// stopped before it runs its checks.
pub(super) fn staging_moves(
    world: &World,
    path: &'static str,
    seconds: f64,
    waits: &'static [bool],
) {
    let (hub, git, clock) = (world.hub.clone(), world.git.clone(), world.clock.clone());
    let count = AtomicU32::new(0);
    world.gate.during_recheck(move || {
        let n = count.fetch_add(1, Ordering::SeqCst);
        let Some(waits) = waits.get(n as usize) else {
            return;
        };
        assert!(hub.other_takes("staging", || {
            git.land_other(&[(path, &format!("landed {n}"))]);
        }));
        clock.advance(seconds);
        let activity = steps::current().expect("the landing's activity");
        // Only a hang ends the first of these waits without a stop. The second gives a watcher
        // that is wrong the time to stop the recheck.
        let limit = Duration::from_secs(if *waits { 120 } else { 0 });
        assert_eq!(activity.wait_stop_requested(limit), *waits);
    });
}

/// `staging` moves under a recheck that already runs for longer than a turn may last. Its checks
/// would have to run again on the new tip, so they do not run on the old one at all: the check
/// ran twice for this landing before, and now runs once, on the commit that is pushed.
#[test]
fn a_long_recheck_ends_when_staging_changes_what_it_reads() {
    let world = gated_ticket();
    world.git.land_other(&[("b.txt", "since the base")]);
    staging_moves(&world, "b.txt", LONG_S, &[true]);

    let (activity, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(!activity.stop_requested());
    assert_eq!(rechecks(&world), [vec![], vec!["unit:both".to_owned()]]);
    assert!(
        reply.text.contains("so it was ended after 241 s"),
        "{}",
        reply.text
    );
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
    assert_eq!(world.hub.turns_taken(), 0);
    assert_eq!(world.git.pushes().len(), 1);
    // The tree was kept from one pass to the next, and is free again.
    assert_eq!(world.trees.leased.lock().unwrap().len(), 1);
    assert_eq!(world.trees.landing.lock().unwrap().len(), 1);
}

/// The commit that ends the recheck does not compile together with the change.
#[test]
fn a_recheck_ended_for_a_commit_that_breaks_its_build_is_refused_on_the_new_tip() {
    let world = gated_ticket();
    world.git.land_other(&[("b.txt", "since the base")]);
    staging_moves(&world, "b.txt", LONG_S, &[true]);
    does_not_compile_with(
        &world,
        vec![("a.txt", NEW_SIGNATURE), ("b.txt", "landed 0")],
    );

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(reply.text.contains("passes on staging"), "{}", reply.text);
    assert!(world.git.pushes().is_empty());
    assert_eq!(world.hub.holder("staging"), None);
}

/// A recheck of 4 minutes fits in a turn, so it runs to its end and is timed, and the landing
/// takes its turn for the next pass. So does one that `staging` leaves with nothing to repeat:
/// the next pass pushes on its results.
#[test]
fn a_recheck_that_fits_in_a_turn_or_is_still_of_use_runs_to_its_end() {
    for (path, seconds, second, turns) in [
        ("b.txt", SHORT_S, vec!["unit:both".to_owned()], 1),
        ("z.txt", LONG_S, vec![], 0),
    ] {
        let world = gated_ticket();
        world.git.land_other(&[("b.txt", "since the base")]);
        staging_moves(&world, path, seconds, &[false]);

        let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert_eq!(rechecks(&world), [vec!["unit:both".to_owned()], second]);
        assert_eq!(world.hub.turns_taken(), turns, "{}", reply.text);
    }
}

/// `staging` moves in every pass. The pass after one that was ended runs to its end, so the
/// landing always gets on with a long compile.
#[test]
fn two_rechecks_in_a_row_are_never_ended() {
    let world = gated_ticket();
    world.git.land_other(&[("b.txt", "since the base")]);
    staging_moves(&world, "b.txt", LONG_S, &[true, false, true]);

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let whole = vec!["unit:both".to_owned()];
    assert_eq!(rechecks(&world), [vec![], whole.clone(), vec![], whole]);
}

/// Every landing tree is busy when the landing needs one, and `staging` moves before one is
/// free. The pass begins again on the new tip and runs nothing on the old one.
#[test]
fn a_recheck_does_not_begin_on_a_tip_that_moved_while_it_waited_for_a_tree() {
    let mut world = gated_ticket();
    world.git.land_other(&[("b.txt", "since the base")]);
    let busy = world.trees.landing.lock().unwrap().pop().unwrap();
    let (trees, git, clock) = (world.trees.clone(), world.git.clone(), world.clock.clone());
    let busy = std::sync::Mutex::new(Some(busy));
    Arc::get_mut(&mut world.landing).unwrap().pause = Arc::new(move |seconds| {
        clock.advance(seconds);
        if let Some(tree) = busy.lock().unwrap().take() {
            git.land_other(&[("b.txt", "landed meanwhile")]);
            trees.landing.lock().unwrap().push(tree);
        }
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(rechecks(&world), [["unit:both"]]);
    assert!(reply.text.contains("so nothing ran"), "{}", reply.text);
    assert_eq!(world.hub.turns_taken(), 0);
    assert_eq!(world.git.pushes().len(), 1);
}

/// The second landing already holds the only replay tree when it puts the first one's patch
/// on staging. The first landing withdraws its wait while the tree is still occupied.
#[test]
fn a_replay_cancels_its_wait_when_another_landing_delivers_its_patch() {
    let mut world = gated_ticket();
    world.git.land_other(&[("b.txt", "since the base")]);
    let _busy = world.trees.landing.lock().unwrap().pop().unwrap();
    let (trees, git, clock) = (world.trees.clone(), world.git.clone(), world.clock.clone());
    let polls = Arc::new(AtomicU32::new(0));
    let pauses = polls.clone();
    Arc::get_mut(&mut world.landing).unwrap().pause = Arc::new(move |seconds| {
        assert_eq!(
            pauses.fetch_add(1, Ordering::SeqCst),
            0,
            "obsolete replay waited again"
        );
        assert_eq!(trees.landing_waiters.lock().unwrap().len(), 1);
        git.land_other(&[("a.txt", NEW_SIGNATURE)]);
        clock.advance(seconds);
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Usage, "{}", reply.text);
    assert!(
        reply
            .text
            .contains("nothing to land: staging holds every commit"),
        "{}",
        reply.text
    );
    assert_eq!(polls.load(Ordering::SeqCst), 1);
    assert!(world.trees.landing_waiters.lock().unwrap().is_empty());
    assert!(rechecks(&world).is_empty());
    assert!(world.git.pushes().is_empty());
}

/// A verdict-mode world with two independent set checks (`unit:set_a` and `unit:set_b`) that share
/// a core crate edited by the ticket.
pub(super) fn two_set_world() -> World {
    let mut world = in_verdict_mode(super::super::world_with_checks(vec![
        ("unit:set_a", vec!["cards/set_a/a.rs", "crates/core/lib.rs"]),
        ("unit:set_b", vec!["cards/set_b/b.rs", "crates/core/lib.rs"]),
    ]));
    world.ctx.config.land.recheck_builds = true;
    world.gate.builds.lock().unwrap().push("unit");
    world.hold("tree-01", "t.1", "local_a", &[("crates/core/lib.rs", "v2")]);
    store_verdict(&world, &base_of(&world));
    world.git.land_other(&[
        ("cards/set_a/a.rs", "base a"),
        ("cards/set_b/b.rs", "base b"),
    ]);
    world
}

/// An unrelated commit touching only `set_b` does not abort an in-flight recheck that is also
/// checking `set_a`. Pass 1 finishes and preserves `unit:set_a`, so pass 2 only re-runs
/// `unit:set_b` and lands.
#[test]
fn unrelated_set_commit_does_not_abort_in_flight_recheck_and_reuses_untouched_verdict() {
    let world = two_set_world();
    staging_moves(&world, "cards/set_b/b.rs", LONG_S, &[false]);

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        !reply.text.contains("changed what the recheck reads"),
        "{}",
        reply.text
    );
    assert_eq!(
        rechecks(&world),
        [
            vec!["unit:set_a".to_owned(), "unit:set_b".to_owned()],
            vec!["unit:set_b".to_owned()],
        ]
    );
    assert_eq!(world.git.pushes().len(), 1);
}

/// Preserving compiled check verdicts across passes lets pass 2 run only the invalidated check so
/// it finishes within the 4-minute turn cap and earns a turn on the next pass.
#[test]
fn preserved_verdicts_let_pass_2_complete_within_the_turn_cap() {
    let world = two_set_world();
    let (hub, git, clock) = (world.hub.clone(), world.git.clone(), world.clock.clone());
    let count = AtomicU32::new(0);
    world.gate.during_recheck(move || {
        let n = count.fetch_add(1, Ordering::SeqCst);
        if n == 0 {
            // Pass 1 runs both checks (300 s > 4 min cap) and loses to a set_b commit.
            clock.advance(300.0);
            assert!(hub.other_takes("staging", || {
                git.land_other(&[("cards/set_b/b.rs", "moved 1")]);
            }));
        } else if n == 1 {
            // Pass 2 reuses unit:set_a and only runs unit:set_b (150 s <= 4 min cap).
            clock.advance(150.0);
            assert!(hub.other_takes("staging", || {
                git.land_other(&[("cards/set_b/b.rs", "moved 2")]);
            }));
        } else {
            // Pass 3 holds the turn lease, so another machine cannot move staging.
            clock.advance(150.0);
            assert!(!hub.other_takes("staging", || {
                git.land_other(&[("cards/set_b/b.rs", "blocked")]);
            }));
        }
    });

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(
        rechecks(&world),
        [
            vec!["unit:set_a".to_owned(), "unit:set_b".to_owned()],
            vec!["unit:set_b".to_owned()],
            vec!["unit:set_b".to_owned()],
        ]
    );
    assert_eq!(world.hub.turns_taken(), 1);
    assert_eq!(world.git.pushes().len(), 1);
}

/// Only a gate on a base older than the tip ends at its first fault. The next pass is on the
/// tip, so a fault of the change's own is reported there and no third pass begins.
#[test]
fn a_gate_ends_at_a_fault_only_while_the_base_is_older_than_the_tip() {
    for (behind, own, exit, ends) in [
        (true, false, Exit::Success, vec![true, false]),
        (true, true, Exit::CheckFailed, vec![true, false]),
        (false, true, Exit::CheckFailed, vec![false]),
    ] {
        let world = in_verdict_mode(super::super::world_with_checks(vec![(
            "other:ok",
            vec!["a.txt", "d.txt"],
        )]));
        // The listing fails for the change's own edit, or for what staging held at the base.
        let fault = if own {
            ("other", "a.txt", "mine")
        } else {
            ("other", "d.txt", "unready")
        };
        world.gate.incomplete_family_by.lock().unwrap().push(fault);
        world.git.land_other(&[("d.txt", "unready")]);
        world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
        if behind {
            world.git.land_other(&[("d.txt", "ready")]);
        }

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, exit, "{}", reply.text);
        assert_eq!(*world.gate.ends_at_fault.lock().unwrap(), ends);
    }
}

#[test]
fn a_build_after_an_incomplete_listing_runs_again_for_each_changed_input() {
    for path in ["b.txt", "generated.rs", "features.toml"] {
        let world = super::older_base::incomplete_after_build_failure();
        world
            .git
            .land_other(&[("d.txt", "ready"), (path, "changed")]);

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert_eq!(
            &super::rebased::judged(&world)[2..],
            &[vec!["unit", "client"]],
            "{path}"
        );
        assert_eq!(world.git.pushes().len(), 1);
    }
}

#[test]
fn a_build_kept_after_an_incomplete_listing_can_still_break_on_replay() {
    let world = super::older_base::incomplete_after_build_failure();
    world.git.land_other(&[("d.txt", "ready")]);
    let git = world.git.clone();
    world.queue_hook(move || git.land_other(&[("b.txt", OLD_CALL)]));
    does_not_compile_with(&world, vec![("a.txt", "mine"), ("b.txt", OLD_CALL)]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert_eq!(&super::rebased::judged(&world)[2..], &[vec!["client"]]);
    assert_eq!(rechecks(&world)[0], ["unit:both"]);
    assert!(reply.text.contains("does not compile"), "{}", reply.text);
    assert!(world.git.pushes().is_empty());
}
