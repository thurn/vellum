use super::*;

#[test]
fn the_committed_family_switch_enables_rolls_back_and_reenables_the_same_daemon() {
    let world = World::new();
    let mut ctx = world.ctx("m-1");
    for (sha, on) in [("bbbb001", true), ("bbbb002", false), ("bbbb003", true)] {
        let tip = commit(sha);
        world.land(&tip);
        let config = CONFIG.replace(
            "[gate]",
            &format!("[gate]\nzero_extra_builds=true\nfamily_shares={on}"),
        );
        world.git.set_file(
            &tip,
            "ignite.toml",
            &format!("{config}\n[candidate]\nenabled=true\ncanonical_hosts.linux=\"local\""),
        );
        assert!(crate::manifests::candidate_policy_changed(&ctx));
        crate::manifests::refresh_tip_policy(&mut ctx);
        assert_eq!(ctx.config.family_shares(), on);
        assert!(!crate::manifests::candidate_policy_changed(&ctx));
    }
}

#[test]
fn a_recent_nightly_failure_outranks_a_full_family_share_but_still_costs_cpu() {
    use crate::checks::Scoring;
    use ignite_core::tipround::shared::Policy;
    use ignite_store::hub::candidate_round;

    for (limit, exact) in [(180, false), (1, false), (180, true)] {
        let world = World::new();
        let tip = commit("bbbb001");
        world.land(&tip);
        world.work.add_landing("tk.1", &[tip.as_str()], &["src/a"]);
        let (mut ctx, mut verifier, db) = shared::shared(&world);
        ctx.config.candidate.budget_cpu_minutes = limit;
        ctx.config.gate.zero_extra_builds = true;
        ctx.config.gate.family_shares = true;
        let mut policy = Policy::from_config(&ctx.config);
        policy.rotation.insert("unit".into());
        policy.protected = Some(std::collections::BTreeSet::new());
        candidate_round::publish(&db.lock().unwrap(), &policy).unwrap();
        assert_eq!(verifier.next_target(&ctx).unwrap(), Some(tip.clone()));
        let mut listed = crate::checks::tests::candidate_recordings();
        let witness = listed.remove(listed.iter().position(TipCheck::witness).unwrap());
        let first = listed.pop().unwrap();
        // A different digest in the cache never discharges this candidate's obligation.
        let key = if exact {
            witness.key.clone()
        } else {
            check("small-other-seat", 'f').key
        };
        world.store(&key, Outcome::Pass, "m-2");
        let costs = [(&first, 10.), (&witness, 0.)]
            .into_iter()
            .map(|(c, value)| {
                let mut score = budget::scored(c.check.as_str(), 0);
                score.share = Some(ignite_core::score::shares::Share {
                    value,
                    seconds: 120.,
                    limit: 120.,
                });
                score
            })
            .collect();
        *world.work.scoring.lock().unwrap() = Some(Scoring {
            areas: vec![],
            checks: costs,
        });
        world.work.set_checks(&tip, vec![first, witness.clone()]);
        let outcome = verifier.verify(&ctx, &tip).unwrap();
        if exact {
            assert_eq!(outcome, TipOutcome::Verified);
            let runs = world.work.runs();
            assert!(runs.iter().flat_map(|r| &r.2).all(|c| c != &witness.check));
            let budget = world.hub.tip_rounds().pop().unwrap().budget.unwrap();
            assert_eq!((budget.forced, budget.after, budget.within), (0, 0, 1));
        } else if limit == 180 {
            assert_eq!(outcome, TipOutcome::Verified);
            assert_eq!(world.work.runs()[0].2, [witness.check]);
            let budget = world.hub.tip_rounds().pop().unwrap().budget.unwrap();
            assert_eq!((budget.forced, budget.after, budget.within), (1, 1, 0));
            assert!((budget.forced_billions - 120. * budget.rate).abs() < 1e-6);
        } else {
            assert!(matches!(outcome, TipOutcome::Waiting { .. }));
            assert_ne!(world.master(), tip);
            assert!(world.work.runs().is_empty());
        }
    }
}

/// While family shares are off, a candidate requires before promotion only what the tip budget
/// selects, and leaves the rest until after `master` moves, as rounds did before candidates.
#[test]
fn without_family_shares_a_candidate_runs_the_checks_past_the_tip_budget_after_promotion() {
    use crate::checks::Scoring;
    use ignite_core::budget::DEFAULT_TIP_RATE;
    use ignite_store::hub::candidate_round;

    let world = World::new();
    let tip = commit("bbbb001");
    world.land(&tip);
    world.work.add_landing("tk.1", &[tip.as_str()], &["src/a"]);
    let (mut ctx, mut verifier, db) = shared::shared(&world);
    // 250 billion at the default rate: two checks of 100 billion fit, the other two do not.
    ctx.config.tip.seconds = 250.0 / DEFAULT_TIP_RATE;
    *world.work.scoring.lock().unwrap() = Some(Scoring {
        areas: vec!["src".to_owned()],
        checks: vec![
            budget::scored("unit:a", 9),
            budget::scored("unit:b", 6),
            budget::scored("unit:c", 1),
            budget::scored("unit:d", 0),
        ],
    });
    let listed = ['a', 'b', 'c', 'd'].map(|c| check(&c.to_string(), c));
    world.work.set_checks(&tip, listed.to_vec());
    assert_eq!(verifier.next_target(&ctx).unwrap(), Some(tip.clone()));

    assert_eq!(verifier.verify(&ctx, &tip).unwrap(), TipOutcome::Verified);
    assert_eq!(world.master(), tip);
    let mut before: Vec<_> = world
        .work
        .pre_move
        .lock()
        .unwrap()
        .iter()
        .filter(|(_, before)| *before)
        .map(|(name, _)| name.clone())
        .collect();
    before.sort();
    assert_eq!(before, ["unit:a", "unit:b"].map(name));
    // Only the two checks within the tip budget were charged to the candidate's allowance.
    let reserved = candidate_round::status(&db.lock().unwrap())
        .unwrap()
        .unwrap()
        .reserved_cpu_s;
    let check_s = 100.0 / ignite_core::score::BILLIONS_PER_CPU_SECOND;
    assert!((reserved - 2.0 * check_s).abs() < 1e-6, "{reserved}");
    // The other two ran once `master` had moved.
    let ran: usize = world.work.runs().iter().map(|run| run.2.len()).sum();
    assert_eq!(ran, 4);
}

fn record_build_and_peer_reserve(db: &std::sync::Mutex<rusqlite::Connection>, tip: &Commit) {
    use ignite_core::config::Os;
    use ignite_core::tipround::shared::Command;
    use ignite_store::hub::candidate_round;

    let mut conn = db.lock().unwrap();
    conn.execute(
        "INSERT INTO records(machine,verb,class,queued_s,wall_s,cpu_s,peak_mb,ignite,at)
         VALUES ('m-1','build','tip',0,0,2800.0,0,'x','now')",
        [],
    )
    .unwrap();
    let begin = Command::Begin {
        commit: tip.clone(),
        platform: Os::Macos,
    };
    let serial = candidate_round::apply(&mut conn, &begin, Timestamp::EPOCH)
        .unwrap()
        .serial
        .unwrap();
    let peer_forced = (0..600)
        .map(|i| {
            (
                CheckName::new(format!("client-interface:{i}")).unwrap(),
                10.0,
            )
        })
        .collect();
    let reserve = Command::Attempt {
        serial,
        request: Box::new(Command::Reserve {
            commit: tip.clone(),
            platform: Os::Macos,
            checks: peer_forced,
        }),
    };
    let mac = candidate_round::apply(&mut conn, &reserve, Timestamp::EPOCH).unwrap();
    assert!(mac.shortfall.is_some());
}

#[test]
fn high_build_cpu_and_large_peer_forced_checks_do_not_starve_queued_checks() {
    use crate::checks::Scoring;
    use ignite_core::config::Os;
    use ignite_core::tipround::shared::Policy;
    use ignite_store::hub::candidate_round;

    let world = World::new();
    let tip = commit("bbbb001");
    world.land(&tip);
    world.work.add_landing("tk.1", &[tip.as_str()], &["src/a"]);
    let (mut ctx, mut verifier, db) = shared::shared(&world);
    ctx.config.candidate.budget_cpu_minutes = 180;
    ctx.config.candidate.platform_shares = true;
    ctx.config
        .candidate
        .canonical_hosts
        .insert(Os::Macos, "peer".into());
    ctx.config.gate.zero_extra_builds = true;
    ctx.config.gate.family_shares = true;
    {
        let conn = db.lock().unwrap();
        let seen = Timestamp::EPOCH.to_string();
        conn.execute(
            "INSERT OR REPLACE INTO machines (id, name, os, cores, memory_mb, version, last_seen) VALUES
               ('m-1','local','linux',32,131072,'x',?1),
               ('m-peer','peer','macos',28,98304,'x',?1)",
            [seen],
        )
        .unwrap();
        let mut policy = Policy::from_config(&ctx.config);
        policy.protected = Some(std::collections::BTreeSet::new());
        candidate_round::publish(&conn, &policy).unwrap();
    }
    assert_eq!(verifier.next_target(&ctx).unwrap(), Some(tip.clone()));
    record_build_and_peer_reserve(&db, &tip);

    let mut witness = check("witness", 'a');
    witness.kind = crate::tip::TipCheckKind::Witness;
    let mut all = vec![witness];
    all.extend((0..20).map(|i| check(&format!("queued-{i}"), 'b')));
    let costs = all
        .iter()
        .map(|c| {
            let mut score = budget::scored(c.check.as_str(), 1);
            score.share = Some(ignite_core::score::shares::Share {
                value: 1.0,
                seconds: 20.0,
                limit: 1_000.0,
            });
            score
        })
        .collect();
    *world.work.scoring.lock().unwrap() = Some(Scoring {
        areas: vec![],
        checks: costs,
    });
    world.work.set_checks(&tip, all);

    let _outcome = verifier.verify(&ctx, &tip).unwrap();
    let budget = world.hub.tip_rounds().pop().unwrap().budget.unwrap();
    assert_eq!(budget.forced, 1);
    assert_eq!(
        budget.within, 20,
        "local queued checks should not be starved by peer forced checks or build CPU"
    );
}

#[test]
fn family_shares_clears_owed_coverage_when_overflow_moves_to_nightly() {
    use crate::checks::Scoring;
    use ignite_core::config::Os;
    use ignite_core::tipround::{
        DeferredPlatform, PlatformVerification, TipCoverage, shared::Policy,
    };
    use ignite_core::traits::Clock;
    use ignite_store::hub::candidate_round;

    let world = World::new();
    let master = world.master();
    let tip = commit("bbbb001");
    world.land(&tip);
    world.work.add_landing("tk.1", &[tip.as_str()], &["src/a"]);
    let (mut ctx, mut verifier, db) = shared::shared(&world);
    ctx.config.candidate.budget_cpu_minutes = 180;
    ctx.config.gate.zero_extra_builds = true;
    ctx.config.gate.family_shares = true;
    {
        let conn = db.lock().unwrap();
        let mut policy = Policy::from_config(&ctx.config);
        policy.rotation.insert("unit".into());
        policy.protected = Some(std::collections::BTreeSet::new());
        candidate_round::publish(&conn, &policy).unwrap();
    }
    world.hub.set_tip_coverage(TipCoverage {
        platforms: [(
            Os::Linux,
            PlatformVerification {
                through: master.clone(),
                deferred: Some(DeferredPlatform {
                    since: master.clone(),
                    last_good: master,
                    families: ["unit".to_owned()].into(),
                    owed_since: [("unit".to_owned(), world.clock.now())].into(),
                    swept: std::collections::BTreeMap::new(),
                }),
            },
        )]
        .into(),
        ..TipCoverage::default()
    });
    assert_eq!(verifier.next_target(&ctx).unwrap(), Some(tip.clone()));

    let mut kept = check("kept", 'a');
    kept.key.platform = Some(Os::Linux);
    let mut overflow = check("overflow", 'b');
    overflow.key.platform = Some(Os::Linux);
    let costs = [(&kept, 10.0), (&overflow, 1.0)]
        .into_iter()
        .map(|(c, value)| {
            let mut score = budget::scored(c.check.as_str(), 0);
            score.share = Some(ignite_core::score::shares::Share {
                value,
                seconds: 120.0,
                limit: 120.0,
            });
            score
        })
        .collect();
    *world.work.scoring.lock().unwrap() = Some(Scoring {
        areas: vec![],
        checks: costs,
    });
    world.work.set_checks(&tip, vec![kept, overflow]);

    let outcome = verifier.verify(&ctx, &tip).unwrap();
    assert_eq!(outcome, TipOutcome::Verified);
    let budget = world.hub.tip_rounds().pop().unwrap().budget.unwrap();
    assert_eq!((budget.within, budget.after), (1, 1));
    let coverage = world.hub.tip_coverage().unwrap();
    assert!(
        coverage.platforms[&Os::Linux].deferred.is_none(),
        "overflow accepted into nightly rotation must not leave legacy tip_coverage owed: {:?}",
        coverage.platforms[&Os::Linux].deferred
    );
}
