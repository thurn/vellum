//! Candidate failures need owners before a search that may yield to a newer cut.

use super::*;
use ignite_core::protocol::hub::RegressionRepair;
use ignite_core::tipround::{EarlyCut, shared::Command};
use std::time::Duration;

#[test]
fn a_pinned_failure_finishes_independent_families_and_searches_them_together() {
    let world = World::new();
    for i in 1..=5 {
        world.work.add_landing(
            &format!("tk.{i}"),
            &[&format!("bbbb00{i}")],
            &["src/a", "src/b"],
        );
    }
    let tip = commit("bbbb004");
    world.land(&tip);
    let (ctx, mut verifier, store) = shared(&world);
    assert_eq!(verifier.next_target(&ctx).unwrap(), Some(tip.clone()));
    world.land(&commit("bbbb005"));
    let hub = world.hub.clone();
    world.work.on_run.lock().unwrap().insert(
        commit("bbbb002"),
        Arc::new(move || {
            let reports = hub.regressions();
            assert_eq!(reports.len(), 2);
            for name in [name("a:bad"), name("b:bad")] {
                assert!(reports.iter().any(|r| r.check == name
                    && r.caused_by.is_none()
                    && r.first_bad == commit("bbbb004")
                    && r.last_good == commit("aaaa000")));
            }
        }),
    );
    let a = native("a", 'a');
    let b = native("b", 'b');
    world.work.set_checks(&tip, vec![a.clone(), b.clone()]);
    for check in [&a, &b] {
        world.work.set_outcome(&tip, &check.check, Outcome::Fail);
        world
            .work
            .set_outcome(&commit("bbbb003"), &check.check, Outcome::Fail);
    }
    world
        .git
        .set_committed_at(&tip, Timestamp::EPOCH.plus_seconds(-86400.0));
    assert!(matches!(
        verifier.verify(&ctx, &tip).unwrap(),
        TipOutcome::Failed { .. }
    ));
    let reports = world.hub.regressions();
    assert_eq!(reports.len(), 4);
    for report in &reports[2..] {
        assert_eq!(report.caused_by, Some(ticket("tk.3")));
        assert_eq!(report.first_bad, commit("bbbb003"));
        assert_eq!(report.last_good, commit("bbbb002"));
    }
    let runs = world.work.runs();
    assert!(runs.iter().all(|(_, at, _, _)| *at != commit("bbbb005")));
    for (_, at, checks, _) in &runs {
        if *at != tip {
            assert_eq!(checks.len(), 2);
        }
    }
    assert!(
        runs.iter()
            .any(|(_, at, _, fresh)| *at == commit("bbbb003") && *fresh)
    );
    assert!(
        candidate_round::status(&store.lock().unwrap())
            .unwrap()
            .unwrap()
            .pinned
            .is_none()
    );
    assert_eq!(verifier.next_target(&ctx).unwrap(), Some(commit("bbbb005")));
}

fn failing_candidate(world: &World) -> (Commit, Commit, TipCheck) {
    let midpoint = commit("bbbb001");
    let tip = commit("bbbb002");
    world
        .work
        .add_landing("tk.1", &[midpoint.as_str()], &["src/a"]);
    world.work.add_landing("tk.2", &[tip.as_str()], &["src/a"]);
    world.land(&tip);
    let failing = check("a", 'a');
    world.work.set_checks(&tip, vec![failing.clone()]);
    world.work.set_outcome(&tip, &failing.check, Outcome::Fail);
    (midpoint, tip, failing)
}

/// Stop even a probe that cannot return before cancellation. Only the round
/// can finish its attempt and let the hub cut the waiting commit.
#[test]
fn an_urgent_cut_interrupts_a_running_probe_and_the_next_turn_verifies_it() {
    let world = World::new();
    let (midpoint, tip, failing) = failing_candidate(&world);
    let (ctx, _, store) = recovery(&world);
    let latest = commit("bbbb003");
    world
        .work
        .add_landing("tk.3", &[latest.as_str()], &["src/a"]);
    world.work.set_checks(&latest, vec![check("a", 'b')]);
    let git = world.git.clone();
    let hub = ctx.hub.clone();
    let to = latest.clone();
    world.work.on_run.lock().unwrap().insert(
        midpoint,
        Arc::new(move || {
            git.set_tip("staging", to.clone());
            hub.candidate_round(&Command::Urgent {
                commit: to.clone(),
                reason: EarlyCut::Operator,
                staging: Some(to.clone()),
            })
            .unwrap();
            assert!(
                crate::steps::current()
                    .unwrap()
                    .wait_stop_requested(Duration::from_secs(30))
            );
        }),
    );
    let dir = ignite_core::test_files::temp_dir()
        .join(format!("ignite-tip-search-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let verb = TipRoundVerb::new(
        world.work.clone(),
        "test",
        "local",
        Some(dir.join("daemon.db")),
    );
    let server =
        crate::server::Server::new(ctx.clone(), crate::server::Registry::default(), None).unwrap();
    let mut tips =
        TipLoop::new(Arc::new(server), Arc::new(verb)).poll_every(Duration::from_millis(10));
    assert_eq!(
        tips.turn(&ctx, 0).unwrap(),
        Some((
            tip,
            TipOutcome::Failed {
                checks: vec![failing.check],
                promoted: None,
            }
        ))
    );
    assert_eq!(world.hub.regressions().len(), 1);
    assert!(world.hub.reverted_landings().is_empty());
    assert!(
        candidate_round::status(&store.lock().unwrap())
            .unwrap()
            .unwrap()
            .pinned
            .is_none()
    );
    assert_eq!(
        tips.turn(&ctx, 0).unwrap(),
        Some((latest.clone(), TipOutcome::Verified))
    );
    assert_eq!(world.master(), latest);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_search_yields_between_probes_on_timeout_or_a_passing_repair() {
    for repair in [false, true] {
        let world = World::new();
        let (midpoint, tip, failing) = failing_candidate(&world);
        let (ctx, mut verifier, store) = recovery(&world);
        assert_eq!(verifier.next_target(&ctx).unwrap(), Some(tip.clone()));
        let latest = commit("bbbb003");
        world
            .work
            .add_landing("tk.3", &[latest.as_str()], &["src/a"]);
        // A timeout releases the old pin under the ordinary landing threshold.
        // A confirmed repair requests a cut even without a receipt.
        if !repair {
            candidate_round::accept(&store.lock().unwrap(), &latest, Timestamp::EPOCH, false)
                .unwrap();
        }
        let clock = world.clock.clone();
        let hub = world.hub.clone();
        let git = world.git.clone();
        let by = latest.clone();
        let failed = tip.clone();
        world.work.on_run.lock().unwrap().insert(
            midpoint.clone(),
            Arc::new(move || {
                git.set_tip("staging", by.clone());
                if repair {
                    hub.set_regression_repairs(
                        failed.clone(),
                        vec![RegressionRepair {
                            failed: failing.key.clone(),
                            first_bad: failed.clone(),
                            landing: by.clone(),
                            gated_base: Some(failed.clone()),
                        }],
                    );
                } else {
                    clock.advance(round::SEARCH_SECONDS);
                }
            }),
        );
        assert!(matches!(
            verifier.verify(&ctx, &tip).unwrap(),
            TipOutcome::Failed { promoted: None, .. }
        ));
        assert_eq!(world.hub.regressions().len(), 1);
        assert!(world.hub.reverted_landings().is_empty());
        let probes: Vec<_> = world
            .work
            .runs()
            .into_iter()
            .filter(|(_, at, _, fresh)| *at != tip || *fresh)
            .collect();
        assert_eq!(probes.len(), 1, "{probes:?}");
        assert_eq!(probes[0].1, midpoint);
        assert!(
            candidate_round::status(&store.lock().unwrap())
                .unwrap()
                .unwrap()
                .pinned
                .is_none()
        );
        assert_eq!(verifier.next_target(&ctx).unwrap(), Some(latest));
    }
}
