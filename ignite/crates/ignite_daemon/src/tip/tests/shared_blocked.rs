//! What a verifier reports to the hub when a shared candidate round ends blocked.

use super::shared::recovery;
use super::*;
use crate::testhub::SpyHub;
use ignite_core::tipround::shared::{Command, MAX_OBSTACLES, Obstacle};
use std::sync::Mutex;

/// The obstacles and the count left out of each `Blocked` report the verifier sent.
fn blocked_reports(log: &Mutex<Vec<Command>>) -> Vec<(Vec<Obstacle>, u32)> {
    log.lock()
        .unwrap()
        .iter()
        .filter_map(|command| match command {
            Command::Attempt { request, .. } => match request.as_ref() {
                Command::Blocked {
                    obstacles, omitted, ..
                } => Some((obstacles.clone(), *omitted)),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// On 2026-12-13 a client change missed the cache for about 235,000 checks. The candidate's
/// CPU budget admitted part of them, and the verifier reported every check it left unrun as
/// "missing listing or peer result", all 236,933 in one request, so the incident looked like a
/// round that had received no listings at all.
#[test]
fn a_round_past_its_cpu_budget_reports_a_bounded_list_that_names_the_budget() {
    let world = World::new();
    let tip = commit("bbbb001");
    world.land(&tip);
    world.work.add_landing("tk.1", &[tip.as_str()], &["src/a"]);
    let (mut ctx, mut verifier, store) = recovery(&world);
    let log = Arc::new(Mutex::new(Vec::new()));
    ctx.hub = Arc::new(
        SpyHub::new(world.hub.clone())
            .with_candidates(store)
            .recording_candidates(log.clone()),
    );
    assert_eq!(verifier.next_target(&ctx).unwrap(), Some(tip.clone()));
    // The one-minute budget admits 60 checks at the estimate of one CPU second each.
    let checks = (0..100).map(|i| check(&format!("task{i}"), 'a')).collect();
    world.work.set_checks(&tip, checks);
    assert!(matches!(
        verifier.verify(&ctx, &tip).unwrap(),
        TipOutcome::Waiting { .. }
    ));
    let ran: usize = world.work.runs().iter().map(|run| run.2.len()).sum();
    assert!(ran < 100, "the budget admitted every check");
    let reports = blocked_reports(&log);
    assert_eq!(reports.len(), 1);
    let (obstacles, omitted) = &reports[0];
    assert_eq!(obstacles.len(), MAX_OBSTACLES);
    assert_eq!(obstacles.len() + *omitted as usize, 100 - ran);
    for obstacle in obstacles {
        assert!(
            obstacle.cause.ends_with("past the candidate's CPU budget")
                && ignite_core::tipround::shared::missing_result(&obstacle.cause),
            "{obstacle:?}"
        );
    }
    assert_ne!(world.master(), tip);
}

#[test]
fn a_displaced_witness_absent_from_its_familys_authoritative_listing_does_not_block_promotion() {
    let world = World::new();
    let tip = commit("bbbb001");
    world.land(&tip);
    world.work.add_landing("tk.1", &[tip.as_str()], &["src/a"]);
    let (ctx, mut verifier, store) = recovery(&world);
    ignite_store::hub::candidate_round::accept_catches(
        &store.lock().unwrap(),
        &tip,
        &[name("unit:removed")],
        ignite_core::time::Timestamp::EPOCH,
    )
    .unwrap();
    assert_eq!(verifier.next_target(&ctx).unwrap(), Some(tip.clone()));
    world.work.set_checks(&tip, vec![check("ordinary", 'a')]);
    assert_eq!(verifier.verify(&ctx, &tip).unwrap(), TipOutcome::Verified);
    assert_eq!(world.master(), tip);
}

#[test]
fn a_switched_off_displaced_witness_does_not_block_promotion() {
    let world = World::new();
    let tip = commit("bbbb001");
    world.land(&tip);
    world.work.add_landing("tk.1", &[tip.as_str()], &["src/a"]);
    let (ctx, mut verifier, store) = recovery(&world);
    let off = check("flaky", 'a');
    ignite_store::hub::candidate_round::accept_catches(
        &store.lock().unwrap(),
        &tip,
        std::slice::from_ref(&off.check),
        ignite_core::time::Timestamp::EPOCH,
    )
    .unwrap();
    assert_eq!(verifier.next_target(&ctx).unwrap(), Some(tip.clone()));
    world
        .work
        .set_checks(&tip, vec![check("ordinary", 'a'), off.clone()]);
    world.work.switch_off(&tip, &off.check);
    assert_eq!(verifier.verify(&ctx, &tip).unwrap(), TipOutcome::Verified);
    assert_eq!(world.master(), tip);
}

#[test]
fn switching_off_one_failing_check_still_blames_the_remaining_failures() {
    let world = World::new();
    let tip = commit("bbbb001");
    let switchable = check("a", 'a');
    let kept = check("b", 'b');
    world.work.add_landing("tk.1", &[tip.as_str()], &["src/a"]);
    world
        .work
        .set_checks(&tip, vec![switchable.clone(), kept.clone()]);
    world
        .work
        .set_outcome(&tip, &switchable.check, Outcome::Fail);
    world.work.set_outcome(&tip, &kept.check, Outcome::Fail);
    world.land(&tip);
    let (ctx, mut verifier, store) = recovery(&world);
    store
        .lock()
        .unwrap()
        .execute_batch(
            "INSERT INTO checks(name,family,kind,state,check_group) VALUES ('unit:a','unit','regression','on','g');
            INSERT INTO checks(name,family,kind,state,check_group) VALUES ('unit:b','unit','regression','on','g');
            INSERT INTO tickets(id,title,created_at,created_by,updated_at,version)
              VALUES ('tk.2','Repair','now','agent','now',1);
            INSERT INTO regressions(check_name,ticket,first_bad,last_good,state)
              VALUES('unit:a','tk.2','bbbb001','aaaa000','open');
            INSERT INTO check_fix_outcomes(close_seq,check_name,ticket,at,source,outcome)
              VALUES(1,'unit:a','tk.0','1970-01-01T00:00:00.000Z','gate','test-only');",
        )
        .unwrap();
    assert_eq!(verifier.next_target(&ctx).unwrap(), Some(tip.clone()));
    let outcome = verifier.round_at(&ctx, &tip, Seq(0)).unwrap();
    assert!(
        matches!(outcome, TipOutcome::Failed { .. }),
        "must not return Recovered while `unit:b` still fails: {outcome:?}"
    );
    assert_eq!(
        ignite_store::hub::check_state::state(&store.lock().unwrap(), "unit:a").unwrap(),
        Some(ignite_core::protocol::hub::CheckState::Off)
    );
    assert!(
        world
            .hub
            .regressions()
            .iter()
            .any(|report| report.check == kept.check),
        "remaining failing check `unit:b` must still be blamed and reported: {:?}",
        world.hub.regressions()
    );
}
