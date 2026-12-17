//! `[land] recheck_builds`: a replay past commits landed since the gated base runs the build
//! families the gate judged again, so two changes that each compile alone but not together are
//! refused before they reach staging. Only the checks whose inputs both the change and the
//! commits since touch run: in these worlds `a.txt` stands for a crate whose API the change
//! edits, `b.txt` for a crate that depends on it, so `unit:both` is that crate's check, and
//! `c.txt` for an unrelated crate.

use ignite_core::protocol::client::Exit;
use ignite_core::traits::Hub;

use super::{World, base_of, in_verdict_mode, store_verdict, world};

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

fn enable_green(world: &mut World) {
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.candidate.revert_first = true;
    world.ctx.config.repository.green = Some("green".into());
    world
        .hub
        .hub
        .insert_ticket(super::ticket_titled("t.1", "A change"));
}

#[test]
fn a_fresh_exact_verdict_carries_build_proof_without_another_gate() {
    for (enabled, machine, family, publish) in [
        (false, "m-1", "unit", false),
        (true, "m-1", "unit", true),
        (true, "m-2", "unit", false),
        (true, "m-1", "other", false),
    ] {
        let mut world = gated_ticket();
        enable_green(&mut world);
        world.ctx.config.gate.zero_extra_builds = enabled;
        store_verdict(&world, &base_of(&world));
        let key = super::key_now(&world, &base_of(&world));
        let mut verdict = world.hub.verdict(&key).unwrap().unwrap();
        verdict.machine = machine.to_owned();
        verdict.verified_builds = vec![family.to_owned()];
        world.hub.store_verdict(&verdict).unwrap();
        let reply = world.land_as("tree-01", "local_a");
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert!(world.gate.judged.lock().unwrap().is_empty());
        assert!(world.gate.passes.lock().unwrap().is_empty());
        assert_eq!(
            !world.git.repo.lock().unwrap().branch_pushes.is_empty(),
            publish,
            "{}",
            reply.text
        );
    }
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
    enable_green(&mut world);
    let key = super::key_now(&world, &base_of(&world));
    let mut verdict = world.hub.verdict(&key).unwrap().unwrap();
    verdict.verified_builds = vec!["unit".to_owned()];
    world.hub.store_verdict(&verdict).unwrap();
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
fn only_exact_successful_builds_advance_green_in_candidate_mode() {
    for (moved, enabled, recheck, broken, publish) in [
        (true, true, true, false, true),
        (false, true, true, false, false),
        (true, false, true, false, false),
        (true, true, false, false, false),
        (true, true, true, true, false),
    ] {
        let mut world = gated_ticket();
        enable_green(&mut world);
        world.ctx.config.candidate.enabled = enabled;
        world.ctx.config.land.recheck_builds = recheck;
        store_verdict(&world, &base_of(&world));
        if moved {
            world.git.land_other(&[("b.txt", OLD_CALL)]);
        }
        if broken {
            does_not_compile_with(&world, vec![("b.txt", OLD_CALL)]);
        }
        let reply = world.land_as("tree-01", "local_a");
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        let tip = world.git.tip_now();
        let published = world.git.repo.lock().unwrap().branch_pushes.clone();
        let expected = if publish {
            vec![("green".to_owned(), tip)]
        } else {
            vec![]
        };
        assert_eq!(published, expected, "{}", reply.text);
    }
}

#[test]
fn a_real_gate_on_the_exact_push_moves_green_in_either_landing_mode() {
    for verdict in [false, true] {
        let mut world = if verdict {
            in_verdict_mode(world())
        } else {
            world()
        };
        enable_green(&mut world);
        world.ctx.config.land.recheck_builds = false;
        world.gate.builds.lock().unwrap().push("unit");
        world.hold("tree-01", "t.1", "local_a", &[("a.txt", NEW_SIGNATURE)]);
        let reply = world.land_as("tree-01", "local_a");
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        let tip = world.git.tip_now();
        assert_eq!(
            world.git.repo.lock().unwrap().branch_pushes,
            [("green".to_owned(), tip)]
        );
    }
}

#[test]
fn an_unrelated_build_cannot_inherit_a_missing_foreign_result() {
    for verdict in [false, true] {
        for (reuse, proven_parent) in [(false, false), (false, true), (true, false), (true, true)] {
            if reuse && !verdict {
                continue;
            }
            let mut world = if verdict {
                in_verdict_mode(world())
            } else {
                world()
            };
            enable_green(&mut world);
            let proven = world.git.tip_now();
            world
                .git
                .land_other(&[("mobile/phone.rs", "awaiting a different platform")]);
            let green = if proven_parent {
                world.git.tip_now()
            } else {
                proven
            };
            world
                .git
                .repo
                .lock()
                .unwrap()
                .other_tips
                .insert("green".to_owned(), green);
            world.ctx.config.land.recheck_builds = true;
            world.ctx.config.gate.zero_extra_builds = true;
            world.gate.builds.lock().unwrap().push("unit");
            world.hold("tree-01", "t.1", "local_a", &[("a.txt", NEW_SIGNATURE)]);
            if reuse {
                store_verdict(&world, &base_of(&world));
                let key = super::key_now(&world, &base_of(&world));
                let mut receipt = world.hub.verdict(&key).unwrap().unwrap();
                receipt.machine = "m-1".into();
                receipt.verified_builds = vec!["unit".into()];
                world.hub.store_verdict(&receipt).unwrap();
            }
            let reply = world.land_as("tree-01", "local_a");
            assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
            if reuse {
                assert!(world.gate.judged.lock().unwrap().is_empty());
            }
            assert_eq!(
                !world.git.repo.lock().unwrap().branch_pushes.is_empty(),
                proven_parent,
                "{}",
                reply.text
            );
        }
    }
}

#[test]
fn a_reverted_ticket_cannot_reuse_its_verdict_or_skip_a_missing_check() {
    for verdict in [false, true] {
        let mut world = if verdict {
            in_verdict_mode(world())
        } else {
            world()
        };
        enable_green(&mut world);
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

#[test]
fn publishing_green_rechecks_the_lease_and_staging_after_the_push() {
    use crate::land::{Landing, lease};
    use std::sync::atomic::Ordering;

    for lost in [true, false] {
        let mut world = gated_ticket();
        enable_green(&mut world);
        let tip = world.git.tip_now();
        world.hub.steal_after_acquire.store(lost, Ordering::SeqCst);
        let held = lease::try_acquire(&world.ctx, "landing", serde_json::Value::Null)
            .unwrap()
            .unwrap();
        if !lost {
            world.git.land_other(&[("other", "already pushed")]);
        }
        Landing::publish_green(&world.ctx, &tip, Some(&held), true);
        assert!(world.git.repo.lock().unwrap().branch_pushes.is_empty());
    }
}

/// The lease and the incident query both use the real paths of the replay.
fn blocked_world(verdict: bool, green: bool) -> World {
    use ignite_core::config::Os;
    use ignite_core::tipround::shared::{Command, Obstacle, Policy};
    use ignite_core::traits::Clock;
    use ignite_store::hub::candidate_round;
    let mut w = if verdict {
        in_verdict_mode(world())
    } else {
        world()
    };
    enable_green(&mut w);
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
            green: green.then_some(tip.clone()),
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
                broken_build: green,
                omitted: 0,
                obstacles: vec![Obstacle {
                    check: "unit:a".parse().unwrap(),
                    cause: "failed".into(),
                    inputs: vec!["a.txt".into()],
                    broken_green: green,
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
        for (green, delay) in [(true, 45.0 * 60.0), (false, 4.0 * 3600.0)] {
            for (path, late, refused) in [
                ("a.txt", false, false),
                ("a.txt", true, true),
                ("b.txt", true, false),
            ] {
                let w = blocked_world(verdict, green);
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
fn a_disjoint_portable_build_cannot_clear_another_platforms_green_failure() {
    for verdict in [true, false] {
        let w = blocked_world(verdict, true);
        w.gate.builds.lock().unwrap().push("unit");
        w.hold("tree-01", "t.1", "local_a", &[("b.txt", "unrelated")]);
        let reply = w.land_as("tree-01", "local_a");
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert!(w.git.repo.lock().unwrap().branch_pushes.is_empty());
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
fn replay_does_not_compile_a_deferred_client_or_publish_its_green_proof() {
    for moved in [false, true] {
        let mut world = gated_ticket();
        enable_green(&mut world);
        world.ctx.config.gate.zero_extra_builds = true;
        world.gate.builds.lock().unwrap().push("client");
        store_verdict(&world, &base_of(&world));
        let key = super::key_now(&world, &base_of(&world));
        let mut verdict = world.hub.verdict(&key).unwrap().unwrap();
        verdict.families.push("client".to_owned());
        verdict.deferred_builds.push("client".to_owned());
        verdict.verified_builds = vec!["unit".to_owned()];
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
