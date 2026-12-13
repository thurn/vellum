//! A real SQLite selection shared by scripted daemons and checks.

use super::*;
use crate::checks::Scoring;
use crate::testhub::SpyHub;
use ignite_core::tipround::shared::Policy;
use ignite_store::hub::candidate_round;
use std::sync::Mutex;

fn shared(world: &World) -> (Context, TipVerifier, Arc<Mutex<rusqlite::Connection>>) {
    let mut ctx = world.ctx("m-1");
    ctx.config.machine.get_mut("local").unwrap().os = Some(Os::Linux);
    ctx.config.candidate.enabled = true;
    ctx.config
        .candidate
        .canonical_hosts
        .insert(Os::Linux, "local".into());
    ctx.config.candidate.landings = 1;
    ctx.config.candidate.budget_cpu_minutes = 1;
    let conn = ignite_store::hub::open_in_memory().unwrap();
    candidate_round::publish(&conn, &Policy::from_config(&ctx.config)).unwrap();
    for landing in world.work.landings.lock().unwrap().iter() {
        candidate_round::accept(&conn, landing.last().unwrap(), Timestamp::EPOCH, false).unwrap();
    }
    let conn = Arc::new(Mutex::new(conn));
    ctx.hub = Arc::new(SpyHub::new(world.hub.clone()).with_candidates(conn.clone()));
    *world.work.scoring.lock().unwrap() = Some(Scoring::default());
    *world.work.exact_landing_ranges.lock().unwrap() = true;
    (ctx, world.verifier().with_host("local"), conn)
}

fn native(family: &str, hash: char) -> TipCheck {
    let mut check = check(family, hash);
    check.check = name(&format!("{family}:bad"));
    check.key.check = check.check.clone();
    check.family = family.into();
    check.key.platform = Some(Os::Linux);
    check
}

#[test]
fn only_the_canonical_platform_runs_and_the_peer_needs_the_exact_portable_key() {
    let world = World::new();
    let tip = commit("bbbb001");
    world.work.add_landing("tk.1", &[tip.as_str()], &["src/a"]);
    world.land(&tip);
    let (mut ctx, mut local, conn) = shared(&world);
    ctx.config
        .candidate
        .canonical_hosts
        .insert(Os::Windows, "windows".into());
    candidate_round::publish(&conn.lock().unwrap(), &Policy::from_config(&ctx.config)).unwrap();
    let mut extra = world.verifier().with_host("duplicate");
    assert!(extra.next_target(&ctx).unwrap().is_none());
    assert!(extra.verify(&ctx, &tip).is_err());
    assert!(world.work.runs().is_empty());
    local.settled = Some(tip.clone());
    assert!(!local.due(&ctx, &tip));
    assert_eq!(local.next_target(&ctx).unwrap(), Some(tip.clone()));
    let mut portable = check("a", 'a');
    portable.reuse = false;
    let mut windows = native("native", 'c');
    windows.key.platform = Some(Os::Windows);
    windows.reuse = false;
    world
        .work
        .set_checks(&tip, vec![portable.clone(), windows.clone()]);
    world.store(&check("a", 'b').key, Outcome::Pass, "m-1");
    let mut peer = world.verifier().with_host("windows");
    let mut win = ctx.clone();
    win.machine = MachineId::new("m-2").unwrap();
    assert_eq!(peer.next_target(&win).unwrap(), Some(tip.clone()));
    assert!(matches!(
        peer.verify(&win, &tip).unwrap(),
        TipOutcome::Waiting { .. }
    ));
    assert_eq!(world.work.runs()[0].2, [windows.check]);
    assert_eq!(local.verify(&ctx, &tip).unwrap(), TipOutcome::Verified);
    assert_eq!(world.master(), tip);
    assert_eq!(world.work.runs().len(), 2);
    assert_eq!(world.work.runs()[1].2, [portable.check]);
}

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
    assert_eq!(reports.len(), 2);
    for report in reports {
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

#[test]
fn one_touching_landing_still_needs_a_pass_before_it_and_a_fresh_failure() {
    let world = World::new();
    let master = world.master();
    let tip = commit("bbbb001");
    world.work.add_landing("tk.1", &[tip.as_str()], &["src/a"]);
    let (ctx, verifier, _) = shared(&world);
    let a = native("a", 'a');
    world.work.set_outcome(&tip, &a.check, Outcome::Pass);
    assert!(
        verifier
            .candidate_bisect(&ctx, &master, &tip, &[&a])
            .unwrap()
            .is_empty()
    );
    world.work.set_outcome(&tip, &a.check, Outcome::Fail);
    world
        .work
        .set_outcome(&master, &a.check, Outcome::Incomplete);
    assert!(
        verifier
            .candidate_bisect(&ctx, &master, &tip, &[&a])
            .unwrap()
            .is_empty()
    );
    world.work.set_outcome(&master, &a.check, Outcome::Pass);
    assert_eq!(
        verifier
            .candidate_bisect(&ctx, &master, &tip, &[&a])
            .unwrap()[&a.check]
            .first_bad,
        tip
    );
}

#[test]
fn a_held_round_cannot_force_more_checks_than_the_entire_candidate_can_afford() {
    let world = World::new();
    let tip = commit("bbbb001");
    world.land(&tip);
    world.work.add_landing("tk.1", &[tip.as_str()], &["src/a"]);
    world
        .git
        .set_committed_at(&tip, Timestamp::EPOCH.plus_seconds(-86400.0));
    let (ctx, mut verifier, store) = shared(&world);
    assert_eq!(verifier.next_target(&ctx).unwrap(), Some(tip.clone()));
    let checks = (0..61)
        .map(|i| {
            let mut c = check(&format!("task{i}"), 'a');
            c.reuse = false;
            c
        })
        .collect();
    world.work.set_checks(&tip, checks);
    assert!(matches!(
        verifier.verify(&ctx, &tip).unwrap(),
        TipOutcome::Waiting { .. }
    ));
    assert_eq!(
        world
            .work
            .runs()
            .iter()
            .map(|run| run.2.len())
            .sum::<usize>(),
        60
    );
    assert_ne!(world.master(), tip);
    let status = candidate_round::status(&store.lock().unwrap())
        .unwrap()
        .unwrap();
    assert!(status.blocked.unwrap().contains("CPU seconds"));
    assert!(status.pinned.is_none());
}

#[test]
fn fixing_one_check_at_the_tip_cannot_promote_a_broken_earlier_prefix() {
    for exact in [false, true] {
        let world = World::new();
        let a = commit("bbbb001");
        let b = commit("bbbb002");
        let c = commit("bbbb003");
        world
            .work
            .add_landing("tk.1", &[a.as_str()], &["src/first"]);
        world
            .work
            .add_landing("tk.2", &[b.as_str()], &["src/second"]);
        world
            .work
            .add_landing("tk.3", &[c.as_str()], &["src/first"]);
        world.land(&c);
        let (ctx, mut verifier, _) = shared(&world);
        assert_eq!(verifier.next_target(&ctx).unwrap(), Some(c.clone()));
        let first = check("first", 'a');
        let second = check("second", 'b');
        world
            .work
            .set_checks(&a, vec![first.clone(), second.clone()]);
        world
            .work
            .set_checks(&c, vec![check("first", 'c'), check("second", 'd')]);
        world.work.set_outcome(&b, &second.check, Outcome::Fail);
        world.work.set_outcome(&c, &second.check, Outcome::Fail);
        world.store(
            &first.key,
            if exact { Outcome::Pass } else { Outcome::Fail },
            "m-1",
        );
        world.store(&second.key, Outcome::Pass, "m-1");
        let outcome = verifier.verify(&ctx, &c).unwrap();
        let TipOutcome::Failed { promoted, .. } = outcome else {
            panic!("{outcome:?}")
        };
        assert_eq!(promoted, exact.then_some(a.clone()));
        assert_eq!(world.master(), if exact { a } else { commit("aaaa000") });
    }
}

#[test]
fn a_long_running_tip_loop_refreshes_both_activation_and_rollback() {
    let world = World::new();
    let mut ctx = world.ctx("m-1");
    for (sha, enabled) in [("bbbb001", true), ("bbbb002", false)] {
        let tip = commit(sha);
        world.land(&tip);
        world.git.set_file(&tip,"ignite.toml",&format!("{CONFIG}\n[candidate]\nenabled={enabled}\ncanonical_hosts.linux = \"local\"\n[rules]\nauto_freeze=false"));
        crate::manifests::refresh_tip_policy(&mut ctx);
        assert_eq!(ctx.config.effective_candidate().is_some(), enabled);
        assert_eq!(
            ctx.config
                .auto_freeze(&ignite_core::fleet::FleetSettings::default()),
            !enabled
        );
    }
}

fn recovery(world: &World) -> (Context, TipVerifier, Arc<Mutex<rusqlite::Connection>>) {
    let (mut ctx, verifier, store) = shared(world);
    ctx.config.candidate.revert_first = true;
    ctx.config.revert.preflight_checks = vec![name("validator:corpus")];
    candidate_round::publish(&store.lock().unwrap(), &Policy::from_config(&ctx.config)).unwrap();
    (ctx, verifier, store)
}

fn configure_failure(
    world: &World,
    scenario: &str,
    before: &Commit,
    tip: &Commit,
    revert: &Commit,
    failing: &TipCheck,
    build: &TipCheck,
) {
    use ignite_core::traits::RevertOutcome;
    if scenario == "prior revert" {
        world
            .git
            .set_subject(&commit("cccc001"), "revert: undo the change");
    }
    if scenario == "failed corpus" {
        world
            .work
            .set_outcome(revert, &name("validator:corpus"), Outcome::Fail);
    }
    if scenario == "failed build" {
        world.work.set_outcome(revert, &build.check, Outcome::Fail);
    }
    if scenario == "preceding failure" {
        world
            .work
            .set_cached_outcome(before, &failing.check, Outcome::Pass);
        world
            .work
            .set_outcome(before, &failing.check, Outcome::Fail);
    }
    if scenario == "no longer fails" {
        world
            .work
            .set_cached_outcome(tip, &failing.check, Outcome::Fail);
        world.work.set_outcome(tip, &failing.check, Outcome::Pass);
    }
    world.git.script_revert(if scenario == "conflict" {
        RevertOutcome::Conflict {
            files: vec!["src/a".into()],
        }
    } else {
        RevertOutcome::Clean {
            commit: revert.clone(),
        }
    });
}

#[test]
fn an_immediate_revert_requires_a_fresh_adjacent_boundary_and_preflight() {
    for scenario in [
        "clean",
        "conflict",
        "failed corpus",
        "preceding failure",
        "prior revert",
        "self release",
        "release ref",
        "no longer fails",
        "failed build",
    ] {
        let world = World::new();
        let before = commit("bbbb001");
        let tip = commit("cccc002");
        let revert = commit("dddd001");
        world
            .work
            .add_landing("tk.1", &[before.as_str()], &["other"]);
        let path = if scenario == "self release" {
            "ignite/crates/ignite_core/src/lib.rs"
        } else {
            "src/a"
        };
        world
            .work
            .add_landing("tk.2", &["cccc001", tip.as_str()], &[path]);
        world.land(&tip);
        let (mut ctx, mut verifier, _) = recovery(&world);
        ctx.config.repository.green = Some("green".into());
        let failing = check("a", 'a');
        let mut build = native("build", 'f');
        build.kind = TipCheckKind::Build;
        build.inputs = vec!["src".into()].into();
        world
            .work
            .set_checks(&tip, vec![failing.clone(), build.clone()]);
        world.work.set_outcome(&tip, &failing.check, Outcome::Fail);
        world.work.set_output(&failing.check, "the exact problem");
        if scenario == "release ref" {
            ctx.config.repository.release = Some("release".into());
            world.git.set_tip("release", tip.clone());
        }
        configure_failure(&world, scenario, &before, &tip, &revert, &failing, &build);
        assert_eq!(verifier.next_target(&ctx).unwrap(), Some(tip.clone()));
        let outcome = verifier.verify(&ctx, &tip).unwrap();
        let reports = world.hub.reverted_landings();
        if scenario == "clean" {
            assert_eq!(
                reports.len(),
                1,
                "{outcome:?} {:?}",
                world.hub.regressions()
            );
            assert_eq!(reports[0].landed, vec![commit("cccc001"), tip.clone()]);
            assert_eq!(reports[0].checks, vec![failing.check.clone()]);
            assert!(reports[0].output.contains("the exact problem"));
            let runs = world.work.runs();
            for (at, check) in [
                (&tip, &failing.check),
                (&before, &failing.check),
                (&revert, &build.check),
                (&revert, &name("validator:corpus")),
            ] {
                assert!(
                    runs.iter().any(|(_, sha, checks, fresh)| sha == at
                        && checks.contains(check)
                        && *fresh),
                    "{runs:?}"
                );
            }
        } else {
            assert!(reports.is_empty(), "{scenario}: {reports:?}");
            assert!(
                !world.hub.regressions().is_empty(),
                "{scenario}: {outcome:?}"
            );
        }
    }
}

#[test]
fn switching_off_a_check_reuses_the_pin_and_budget_until_a_new_listing_promotes_it() {
    let world = World::new();
    let tip = commit("bbbb001");
    let failing = check("a", 'a');
    world.work.add_landing("tk.1", &[tip.as_str()], &["src/a"]);
    world
        .work
        .set_checks(&tip, vec![failing.clone(), check("b", 'b')]);
    world.work.set_outcome(&tip, &failing.check, Outcome::Fail);
    world.land(&tip);
    let (ctx, mut verifier, store) = recovery(&world);
    store.lock().unwrap().execute_batch(
        "INSERT INTO checks(name,family,kind,state,check_group) VALUES ('unit:a','unit','regression','on','g');
        INSERT INTO tickets(id,title,created_at,created_by,updated_at,version)
          VALUES ('tk.2','Repair','now','agent','now',1);
        INSERT INTO regressions(check_name,ticket,first_bad,last_good,state)
          VALUES('unit:a','tk.2','bbbb001','aaaa000','open');
        INSERT INTO check_fix_outcomes(close_seq,check_name,ticket,at,source,outcome)
          VALUES(1,'unit:a','tk.0','1970-01-01T00:00:00.000Z','gate','test-only');").unwrap();
    assert_eq!(verifier.next_target(&ctx).unwrap(), Some(tip.clone()));
    assert_eq!(
        verifier.round_at(&ctx, &tip, Seq(0)).unwrap(),
        TipOutcome::Recovered
    );
    assert_eq!(
        ignite_store::hub::check_state::state(&store.lock().unwrap(), "unit:a").unwrap(),
        Some(ignite_core::protocol::hub::CheckState::Off)
    );
    let spent = candidate_round::status(&store.lock().unwrap())
        .unwrap()
        .unwrap()
        .reserved_cpu_s;
    assert!(spent > 0.0);
    assert_eq!(verifier.next_target(&ctx).unwrap(), Some(tip.clone()));
    world.work.switch_off(&tip, &failing.check);
    assert_eq!(
        verifier.round_at(&ctx, &tip, Seq(0)).unwrap(),
        TipOutcome::Verified
    );
    assert_eq!(world.master(), tip);
    assert!(world.hub.reverted_landings().is_empty());
    let used = candidate_round::status(&store.lock().unwrap())
        .unwrap()
        .unwrap()
        .reserved_cpu_s;
    assert!((spent - used).abs() < 1e-9);
}

#[test]
fn the_reopened_ticket_requires_both_checks_from_one_culprit() {
    let world = World::new();
    let tip = commit("bbbb001");
    let revert = commit("cccc001");
    let a = check("a", 'a');
    let b = check("b", 'b');
    world
        .work
        .add_landing("tk.1", &[tip.as_str()], &["src/a", "src/b"]);
    world.work.set_checks(&tip, vec![a.clone(), b.clone()]);
    for c in [&a, &b] {
        world.work.set_outcome(&tip, &c.check, Outcome::Fail);
        world
            .work
            .set_output(&c.check, &format!("{} failed", c.check));
    }
    world
        .git
        .script_revert(ignite_core::traits::RevertOutcome::Clean { commit: revert });
    world.land(&tip);
    let (ctx, mut verifier, _) = recovery(&world);
    assert_eq!(verifier.next_target(&ctx).unwrap(), Some(tip.clone()));
    verifier.verify(&ctx, &tip).unwrap();
    let reports = world.hub.reverted_landings();
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert_eq!(reports[0].checks.len(), 2);
    for name in [&a.check, &b.check] {
        assert!(reports[0].checks.contains(name));
        assert!(reports[0].output.contains(&format!("{name} failed")));
    }
}
