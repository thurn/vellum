//! A sweep of deferred checks gives its landing tree to a landing's waiting replay before its
//! next batch, and a train's round does not. Also the order in which a sweep runs its families.

use std::sync::atomic::Ordering;

use super::deferred::{promoting, promoting_with, ran_at, round, ship};
use super::*;
use ignite_core::tipround::shared::train::{FamilyVerdictAge, VerdictAges};
use ignite_core::traits::Clock;

#[test]
fn a_sweep_ends_before_its_next_batch_when_a_replay_waits_for_a_landing_tree() {
    let (fleet, expensive, old) = promoting();
    let mut verifier = fleet.local();
    ship(&fleet, &mut verifier);
    let work = &fleet.world.work;
    work.replay_waits.store(true, Ordering::SeqCst);

    // Two families, one batch each. The first runs even though a replay waits already, so that
    // a stream of landings cannot stop every sweep before it has run anything.
    for check in [&old, &expensive] {
        let before = work.runs().len();
        assert_eq!(
            round(&fleet, &mut verifier),
            TipOutcome::Swept {
                ran: 1,
                failed: vec![]
            }
        );
        assert_eq!(
            ran_at(&fleet, CUT, before),
            std::slice::from_ref(&check.check)
        );
    }
    assert!(verifier.next_candidate(&fleet.linux).unwrap().is_none());
}

/// `promoting_with` asserts that the train's own round ran every check it requires and passed.
#[test]
fn a_trains_round_keeps_its_landing_tree_while_a_replay_waits() {
    promoting_with(|fleet| {
        fleet.world.work.replay_waits.store(true, Ordering::SeqCst);
    });
}

/// The hub measured `zeta`'s oldest verdict two hours ago, because a promotion then reused a
/// result from 30 hours ago, and `unit`'s 20 hours ago. On December 24 a sweep in that state ran
/// the reused family first, and trains ended it before the family that was near the bound. A
/// family keyed to a platform, whose verdict is recent, waits for the one near the bound too.
#[test]
fn a_family_near_the_verdict_bound_runs_before_reused_and_platform_families() {
    let (fleet, expensive, old) = promoting();
    let mut verifier = fleet.local();
    ship(&fleet, &mut verifier);
    let mut native = expensive.clone();
    native.check = name("zz-native:expensive");
    native.key.check = native.check.clone();
    native.key.platform = Some(Os::Linux);
    native.family = "zz-native".into();
    fleet.world.work.set_checks(
        &commit(CUT),
        vec![expensive.clone(), old.clone(), native.clone()],
    );
    let now = fleet.world.clock.now();
    let ago = |hours: f64| now.plus_seconds(-hours * 3600.);
    for (check, hours) in [(&expensive, 20.), (&old, 30.)] {
        let mut scoring = fleet.world.work.scoring.lock().unwrap();
        let records = &mut scoring.as_mut().unwrap().checks;
        let record = records.iter_mut().find(|r| r.check == check.check).unwrap();
        record.last_result = Some(ago(hours));
    }
    let families = [(&expensive, 20.), (&old, 2.), (&native, 3.)]
        .map(|(check, hours)| FamilyVerdictAge {
            family: check.family.clone(),
            check: check.check.clone(),
            newest: ago(hours),
            checks: 1,
        })
        .to_vec();
    let ages = VerdictAges {
        measured_at: now,
        families,
    };
    fleet
        .db
        .lock()
        .unwrap()
        .execute(
            "INSERT OR REPLACE INTO meta(key, value) VALUES ('family_verdict_ages', ?1)",
            [serde_json::to_string(&ages).unwrap()],
        )
        .unwrap();
    let before = fleet.world.work.runs().len();
    round(&fleet, &mut verifier);
    assert_eq!(
        ran_at(&fleet, CUT, before),
        [expensive.check, native.check, old.check]
    );
}

/// When the hub cannot answer for an overdue family's per-check history (for example, after a
/// timeout on a large family), its measured verdict age still puts it ahead of recent families.
#[test]
fn an_overdue_family_without_check_history_still_runs_first() {
    let (fleet, expensive, old) = promoting();
    let mut verifier = fleet.local();
    ship(&fleet, &mut verifier);
    let now = fleet.world.clock.now();
    let ago = |hours: f64| now.plus_seconds(-hours * 3600.);
    {
        let mut scoring = fleet.world.work.scoring.lock().unwrap();
        let records = &mut scoring.as_mut().unwrap().checks;
        // Drop `unit`'s history to simulate a hub timeout for that family, while `zeta` has
        // history from 14 hours ago.
        records.retain(|r| r.check != expensive.check);
        let record = records.iter_mut().find(|r| r.check == old.check).unwrap();
        record.last_result = Some(ago(14.));
    }
    let ages = VerdictAges {
        measured_at: now,
        families: vec![
            FamilyVerdictAge {
                family: expensive.family.clone(),
                check: expensive.check.clone(),
                newest: ago(26.),
                checks: 1,
            },
            FamilyVerdictAge {
                family: old.family.clone(),
                check: old.check.clone(),
                newest: ago(14.),
                checks: 1,
            },
        ],
    };
    fleet
        .db
        .lock()
        .unwrap()
        .execute(
            "INSERT OR REPLACE INTO meta(key, value) VALUES ('family_verdict_ages', ?1)",
            [serde_json::to_string(&ages).unwrap()],
        )
        .unwrap();
    let before = fleet.world.work.runs().len();
    round(&fleet, &mut verifier);
    assert_eq!(ran_at(&fleet, CUT, before), [expensive.check, old.check]);
}
