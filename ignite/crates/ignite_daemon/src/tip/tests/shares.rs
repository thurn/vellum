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
