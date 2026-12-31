//! A sweep of deferred checks gives its landing tree to a landing's waiting replay before its
//! next batch, and a train's round does not. Also the order in which a sweep runs its families.

use std::sync::atomic::Ordering;

use super::deferred::{promoting, promoting_with, ran_at, round, ship};
use super::*;
use ignite_core::tipround::shared::train::{FamilyVerdictAge, VerdictAges};
use ignite_core::traits::Clock;

#[test]
fn a_sweep_defers_and_yields_when_a_replay_waits_for_a_landing_tree() {
    let (fleet, expensive, old) = promoting();
    let mut verifier = fleet.local();
    ship(&fleet, &mut verifier);
    let work = &fleet.world.work;
    work.replay_waits.store(true, Ordering::SeqCst);

    // While a landing's replay waits for a landing tree, the verifier neither schedules a new
    // deferred sweep nor runs checks if a sweep round is already running.
    assert!(verifier.next_candidate(&fleet.linux).unwrap().is_none());
    let before = work.runs().len();
    let master = commit(CUT);
    let selected = crate::tip::candidate::Selected {
        commit: master.clone(),
        descendant: None,
        pin: None,
        recovery: None,
        portable: false,
        held: false,
    };
    assert_eq!(
        verifier
            .round_selected(&fleet.linux, &selected, crate::tip::Seq(0))
            .unwrap(),
        TipOutcome::Swept {
            ran: 0,
            failed: vec![]
        }
    );
    assert!(ran_at(&fleet, CUT, before).is_empty());

    // Once landings are clear, the sweep resumes and checks both families.
    work.replay_waits.store(false, Ordering::SeqCst);
    assert_eq!(
        round(&fleet, &mut verifier),
        TipOutcome::Swept {
            ran: 2,
            failed: vec![]
        }
    );
    assert_eq!(ran_at(&fleet, CUT, before), [old.check, expensive.check]);
    assert!(verifier.next_candidate(&fleet.linux).unwrap().is_none());
}

/// A sweep in which `old` failed, and which then gave its tree to a replay that stopped waiting
/// at once, before `expensive` ran. It has filed nothing.
fn interrupted() -> (Fleet, TipVerifier, TipCheck, TipCheck) {
    let (fleet, expensive, old) = promoting();
    let cut = commit(CUT);
    let work = &fleet.world.work;
    work.set_outcome(&cut, &old.check, Outcome::Fail);
    let mut verifier = fleet.local();
    ship(&fleet, &mut verifier);
    // `old` fails first, and a replay starts to wait just before `expensive` would run.
    work.replay_is_served.store(true, Ordering::SeqCst);
    let hooked = Arc::clone(&fleet.world.work);
    work.before_batches.lock().unwrap().insert(
        "unit".to_owned(),
        Arc::new(move || hooked.replay_waits.store(true, Ordering::SeqCst)),
    );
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
        std::slice::from_ref(&old.check)
    );
    assert!(fleet.world.hub.regressions().is_empty());
    work.before_batches.lock().unwrap().clear();
    (fleet, verifier, expensive, old)
}

/// On December 30, 2026 a sweep gave up its tree, which ended the replay's wait. The sweep then
/// took that for no replay waiting, and rebuilt the client for 15 minutes to search for the
/// culprit of a failure while 667,000 checks waited.
#[test]
fn a_sweep_that_gave_up_its_tree_leaves_the_culprit_search_to_the_next_sweep() {
    let (fleet, mut verifier, expensive, old) = interrupted();
    // The next sweep runs what is left, and files the failure from the result cache.
    let before = fleet.world.work.runs().len();
    assert_eq!(
        round(&fleet, &mut verifier),
        TipOutcome::Swept {
            ran: 1,
            failed: vec![old.check.clone()]
        }
    );
    assert_eq!(ran_at(&fleet, CUT, before), [expensive.check]);
    let filed = fleet.world.hub.regressions();
    assert_eq!(filed.len(), 1, "{filed:?}");
    assert_eq!(filed[0].check, old.check);
}

#[test]
fn a_sweep_with_nothing_left_to_run_files_what_an_interrupted_one_found() {
    let (fleet, mut verifier, expensive, old) = interrupted();
    // Another machine ran the last check meanwhile.
    super::rounds::store_pass(&fleet.linux, &expensive.key);
    assert_eq!(
        round(&fleet, &mut verifier),
        TipOutcome::Swept {
            ran: 0,
            failed: vec![old.check.clone()]
        }
    );
    assert_eq!(fleet.world.hub.regressions().len(), 1);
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

/// If a landing begins waiting for a landing tree while a deferred sweep is already in the
/// middle of a long listing (such as listing `oracle` in `landing-2`), the listing is stopped
/// immediately so the sweep drops its landing tree without marking `master` swept.
#[test]
fn a_deferred_listing_stops_and_yields_when_a_replay_waits() {
    let (fleet, expensive, old) = promoting();
    let mut verifier = fleet.local();
    ship(&fleet, &mut verifier);
    let work = fleet.world.work.clone();
    let saw_stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let saw_stop_hook = saw_stop.clone();
    let work_hook = work.clone();
    *work.before_listing.lock().unwrap() = Some(std::sync::Arc::new(move |_| {
        work_hook.replay_waits.store(true, Ordering::SeqCst);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while std::time::Instant::now() < deadline {
            if crate::steps::stop_requested() {
                saw_stop_hook.store(true, Ordering::SeqCst);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }));

    let steps = crate::steps::Steps::new(fleet.world.clock.clone());
    let activity = steps.begin(
        crate::steps::Kind::Verb("tip-round".to_owned()),
        crate::steps::Work::default(),
    );
    let before = work.runs().len();
    let outcome = {
        let _entered = activity.enter();
        round(&fleet, &mut verifier)
    };
    assert!(
        saw_stop.load(Ordering::SeqCst),
        "in-flight deferred listing must be stopped when a replay waits"
    );
    assert_eq!(
        outcome,
        TipOutcome::Swept {
            ran: 0,
            failed: vec![]
        }
    );
    assert!(ran_at(&fleet, CUT, before).is_empty());

    // Once the replay finishes, the sweep resumes and finishes `master`.
    *work.before_listing.lock().unwrap() = None;
    work.replay_waits.store(false, Ordering::SeqCst);
    assert_eq!(
        round(&fleet, &mut verifier),
        TipOutcome::Swept {
            ran: 2,
            failed: vec![]
        }
    );
    assert_eq!(ran_at(&fleet, CUT, before), [old.check, expensive.check]);
    assert!(verifier.next_candidate(&fleet.linux).unwrap().is_none());
}

/// A sweep reads a family's record when the family's turn comes. On December 30 the record of
/// one family, with 1.4 million checks, took 874 seconds to read, and a sweep read it before it
/// ran any check, though that family was the last to run.
#[test]
fn a_sweep_runs_an_overdue_family_before_it_reads_the_record_of_a_later_one() {
    let (fleet, expensive, old) = promoting();
    let mut verifier = fleet.local();
    ship(&fleet, &mut verifier);
    let work = fleet.world.work.clone();
    // The hub knows no costs, so 51 checks make batches of 50 and 1. The second one's check has
    // waited longest.
    let now = fleet.world.clock.now();
    let zetas: Vec<TipCheck> = (0..51)
        .map(|i| {
            let mut check = old.clone();
            check.check = name(&format!("zeta:{i:02}"));
            check.key.check = check.check.clone();
            check
        })
        .collect();
    {
        let mut scoring = work.scoring.lock().unwrap();
        let records = &mut scoring.as_mut().unwrap().checks;
        let template = records.iter().find(|r| r.check == old.check).unwrap();
        let template = template.clone();
        records.extend(zetas.iter().enumerate().map(|(i, check)| {
            let mut record = template.clone();
            record.check = check.check.clone();
            let hours = if i == 50 { 10. } else { 5. };
            record.last_result = Some(now.plus_seconds(-hours * 3600.));
            record
        }));
    }
    let mut checks = vec![expensive.clone()];
    checks.extend(zetas.iter().cloned());
    work.set_checks(&commit(CUT), checks);
    let ages = VerdictAges {
        measured_at: now,
        families: [(&expensive, 26.), (&old, 11.)]
            .map(|(check, hours)| FamilyVerdictAge {
                family: check.family.clone(),
                check: check.check.clone(),
                newest: now.plus_seconds(-hours * 3600.),
                checks: 1,
            })
            .to_vec(),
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
    work.scored_families.lock().unwrap().clear();
    let read_before = std::sync::Arc::new(std::sync::Mutex::new(None));
    let (seen, reads) = (read_before.clone(), work.clone());
    work.before_batches.lock().unwrap().insert(
        expensive.family.clone(),
        std::sync::Arc::new(move || {
            *seen.lock().unwrap() = Some(reads.scored_families.lock().unwrap().clone());
        }),
    );
    let before = work.runs().len();
    round(&fleet, &mut verifier);
    let ran = ran_at(&fleet, CUT, before);
    assert_eq!(ran.len(), 52);
    assert_eq!(ran[0], expensive.check);
    assert_eq!(*read_before.lock().unwrap(), Some(Vec::new()));
    // The record of `zeta` is read once its turn comes, and puts its older batch first.
    assert_eq!(ran[1], zetas[50].check);
    let zeta = std::collections::BTreeSet::from([old.family]);
    assert_eq!(*work.scored_families.lock().unwrap(), [zeta]);
}
