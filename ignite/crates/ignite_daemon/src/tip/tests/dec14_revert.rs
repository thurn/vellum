use ignite_core::protocol::Outcome;
use ignite_core::traits::RevertOutcome;

use super::shared::recovery;
use super::{TipOutcome, World, check, commit};

/// Replays the December 14 sequence: each round has a new regression while
/// fixes forward land one round late, and the first round's checks exhaust the
/// candidate CPU allowance before bisection starts. Revert-first still bisects,
/// reverts the culprit on the moved staging tip, and advances `master` within
/// two rounds of the first failure.
#[test]
fn dec14_sequence_advances_master_within_two_rounds_via_reverts() {
    let world = World::new();
    let mut tip = commit("bbbb001");
    // Round 1 candidate has 6 landings; `bbbb004` introduces a failure in `unit:a`.
    for i in 1..=6 {
        let sha = commit(&format!("bbbb00{i}"));
        let path = if i % 2 == 0 { "src/a" } else { "src/other" };
        world
            .work
            .add_landing(&format!("tk.{i}"), &[sha.as_str()], &[path]);
        world.land(&sha);
        tip = sha;
    }
    let (ctx, mut verifier, store) = recovery(&world);
    let check_a = check("a", 'a');
    let check_b = check("b", 'b');
    let check_ok = check("ok", 'c');
    world.work.set_checks(
        &tip,
        vec![check_a.clone(), check_b.clone(), check_ok.clone()],
    );
    // `unit:a` passes through `bbbb003` and fails from `bbbb004` onward.
    for i in 4..=6 {
        let sha = commit(&format!("bbbb00{i}"));
        world.work.set_outcome(&sha, &check_a.check, Outcome::Fail);
    }
    assert_eq!(verifier.next_target(&ctx).unwrap(), Some(tip.clone()));

    // Leave only 3 CPU-s of the 60 CPU-s candidate allowance so the 3 checks
    // (`unit:a`, `unit:b`, `unit:ok`) exhaust the allowance before bisection,
    // matching Dec 14 when verification builds consumed the budget.
    store
        .lock()
        .unwrap()
        .execute(
            "INSERT INTO records(machine,verb,class,queued_s,wall_s,cpu_s,peak_mb,ignite,at)
             VALUES('m-1','build','tip',0,57,57,0,'aaaa','now')",
            [],
        )
        .unwrap();

    // While round 1 runs, a new landing arrives on `staging` touching `src/a`
    // and introducing a fresh regression in `unit:b` (and fix-forward for
    // `unit:a` has not landed yet).
    let moved = commit("cccc001");
    world
        .work
        .add_landing("tk.7", &[moved.as_str()], &["src/a", "src/b"]);
    world.land(&moved);
    world.git.set_changed(&tip, &moved, &["src/a", "src/b"]);
    world
        .work
        .set_outcome(&moved, &check_a.check, Outcome::Fail);
    world
        .work
        .set_outcome(&moved, &check_b.check, Outcome::Fail);

    // Reverting `bbbb004` on `cccc001` fixes `unit:a` cleanly (`dddd001`).
    let revert_a = commit("dddd001");
    world.git.script_revert(RevertOutcome::Clean {
        commit: revert_a.clone(),
    });

    // Round 1: fails `unit:a`, bisects past the exhausted CPU allowance, and
    // pushes revert `dddd001` onto `staging`.
    let r1 = verifier.verify(&ctx, &tip).unwrap();
    assert!(matches!(r1, TipOutcome::Failed { .. }), "{r1:?}");
    let reverts = world.hub.reverted_landings();
    assert_eq!(reverts.len(), 1, "round 1 must revert culprit bbbb004");
    assert_eq!(reverts[0].landed, vec![commit("bbbb004")]);
    assert_eq!(reverts[0].revert, revert_a);

    // Round 2: next candidate is `dddd001`. `unit:a` now passes, while `unit:b`
    // (broken by `cccc001`) fails. A fix-forward for `unit:a` arrives one round
    // late (`eeee001`), touching `src/a`.
    world
        .work
        .add_landing("rev.1", &[revert_a.as_str()], &["src/a"]);
    assert_eq!(verifier.next_target(&ctx).unwrap(), Some(revert_a.clone()));
    // `cccc001` changed `src/b`, giving `unit:b` a new input hash (`'d'`).
    let check_b_v2 = check("b", 'd');
    world.work.set_checks(
        &revert_a,
        vec![check("a", 'e'), check_b_v2.clone(), check_ok.clone()],
    );
    world
        .work
        .set_outcome(&revert_a, &check_b_v2.check, Outcome::Fail);
    let late_fix = commit("eeee001");
    world
        .work
        .add_landing("tk.8", &[late_fix.as_str()], &["src/a"]);
    world.land(&late_fix);
    world.git.set_changed(&revert_a, &late_fix, &["src/a"]);
    world
        .work
        .set_outcome(&late_fix, &check_b.check, Outcome::Fail);

    let revert_b = commit("dddd002");
    world.git.script_revert(RevertOutcome::Clean {
        commit: revert_b.clone(),
    });
    let r2 = verifier.verify(&ctx, &revert_a).unwrap();
    assert!(matches!(r2, TipOutcome::Failed { .. }), "{r2:?}");
    let reverts = world.hub.reverted_landings();
    assert_eq!(reverts.len(), 2, "round 2 must revert culprit cccc001");
    assert_eq!(reverts[1].landed, vec![moved.clone()]);
    assert_eq!(reverts[1].revert, revert_b);

    // Verification of `dddd002` (within two rounds of the first failure)
    // promotes `master` past all non-culprit landings.
    world
        .work
        .add_landing("rev.2", &[revert_b.as_str()], &["src/b"]);
    assert_eq!(verifier.next_target(&ctx).unwrap(), Some(revert_b.clone()));
    world
        .work
        .set_checks(&revert_b, vec![check("a", 'f'), check_b, check_ok]);
    let promoted = verifier.verify(&ctx, &revert_b).unwrap();
    assert_eq!(promoted, TipOutcome::Verified);
    assert_eq!(world.master(), revert_b);
}

/// Candidate bisection treats a newly added check (`NotListed` at earlier
/// commits) as passing, and reverts the smallest confirmed bounded range when
/// an intermediate commit cannot be probed.
#[test]
fn candidate_bisect_handles_not_listed_and_reverts_bounded_range() {
    // Part 1: newly added check (`NotListed` before the adding landing).
    {
        let world = World::new();
        let older = commit("bbbb001");
        let adder = commit("bbbb002");
        let revert = commit("cccc001");
        world
            .work
            .add_landing("tk.1", &[older.as_str()], &["src/a"]);
        world
            .work
            .add_landing("tk.2", &[adder.as_str()], &["src/a"]);
        world.land(&older);
        world.land(&adder);
        let (ctx, mut verifier, _) = recovery(&world);
        let new_check = check("a", 'a');
        world.work.set_checks(&adder, vec![new_check.clone()]);
        world
            .work
            .set_outcome(&adder, &new_check.check, Outcome::Fail);
        world
            .work
            .set_outcome(&older, &new_check.check, Outcome::Incomplete);
        world
            .work
            .not_listed
            .lock()
            .unwrap()
            .insert((older, new_check.check.clone()));
        world.git.script_revert(RevertOutcome::Clean {
            commit: revert.clone(),
        });
        assert_eq!(verifier.next_target(&ctx).unwrap(), Some(adder.clone()));
        verifier.verify(&ctx, &adder).unwrap();
        let reverts = world.hub.reverted_landings();
        assert_eq!(reverts.len(), 1);
        assert_eq!(reverts[0].landed, vec![adder]);
    }

    // Only a fresh pass before the range permits undoing both landings.
    for prior in [Outcome::Pass, Outcome::Flaky, Outcome::Fail] {
        let world = World::new();
        let good = commit("bbbb001");
        let mid = commit("bbbb002");
        let tip = commit("bbbb003");
        let revert = commit("cccc002");
        world.work.add_landing("tk.1", &[good.as_str()], &["other"]);
        world.work.add_landing("tk.2", &[mid.as_str()], &["src/a"]);
        world.work.add_landing("tk.3", &[tip.as_str()], &["src/a"]);
        world.land(&good);
        world.land(&mid);
        world.land(&tip);
        let (ctx, mut verifier, _) = recovery(&world);
        let failing = check("a", 'a');
        world.work.set_checks(&tip, vec![failing.clone()]);
        world.work.set_outcome(&good, &failing.check, prior);
        world.work.set_outcome(&tip, &failing.check, Outcome::Fail);
        world
            .work
            .set_outcome(&mid, &failing.check, Outcome::Incomplete);
        world.git.script_revert(RevertOutcome::Clean {
            commit: revert.clone(),
        });
        assert_eq!(verifier.next_target(&ctx).unwrap(), Some(tip.clone()));
        verifier.verify(&ctx, &tip).unwrap();
        let reverts = world.hub.reverted_landings();
        if prior != Outcome::Pass {
            assert!(reverts.is_empty(), "{prior:?}: {reverts:?}");
            continue;
        }
        assert_eq!(reverts.len(), 2, "{reverts:?}");
        assert_eq!(reverts[0].landed, vec![mid]);
        assert_eq!(reverts[1].landed, vec![tip]);
        assert_eq!(reverts[0].revert, revert);
    }
}
