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
