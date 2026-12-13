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

    for limit in [180, 1] {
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
        let mut witness = check("small-other-seat", 'a');
        witness.kind = TipCheckKind::Witness;
        let first = check("popular", 'b');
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
        if limit == 180 {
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
