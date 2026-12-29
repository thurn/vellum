//! While an exclusion that conflicted holds a train, its canonical verifier runs the checks the
//! deferred landing does not affect into the results cache, and the round after the hold reuses
//! their verdicts. On December 29, 2026 such a hold kept train 63 without a verdict for 3 hours
//! and 37 minutes, because its verifiers only swept `master`.

use std::sync::atomic::Ordering;

use super::deferred::{ran_at, round};
use super::nomination::{FIX, nominate};
use super::*;

const NEXT: &str = "cccc009";

/// A held train whose head lists `a`, which reads the deferred landing's file `src/a`, and
/// `other` and `slow`, which do not.
fn held() -> (Fleet, Record, [TipCheck; 3]) {
    let mut fleet = Fleet::new();
    fleet.linux.config.train.sweep_deferred = true;
    let record = fleet.conflicted();
    let checks = [check("a", 'd'), check("other", 'e'), check("slow", 'f')];
    fleet.world.work.set_checks(&commit(FIX), checks.to_vec());
    (fleet, record, checks)
}

fn swept(ran: u32) -> TipOutcome {
    TipOutcome::Swept {
        ran,
        failed: vec![],
    }
}

fn evidence(fleet: &Fleet, pin: &Pin) -> Vec<ignite_core::tipround::shared::train::Evidence> {
    journal::evidence(&fleet.db.lock().unwrap(), pin).unwrap()
}

#[test]
fn a_held_trains_unaffected_checks_run_once_and_the_round_after_the_hold_reuses_them() {
    let (fleet, record, [affected, other, slow]) = held();
    let mut verifier = fleet.local();
    let before = fleet.world.work.runs().len();

    // The tip loop passes the selection to the round's process as text.
    let selected = verifier.next_candidate(&fleet.linux).unwrap().unwrap();
    assert!(selected.held, "{selected:?}");
    assert_eq!(selected.verified_pin(), None);
    assert_eq!(selected.watched_pin(), Some(&record.pin));
    let request = TipRoundVerb::selected_request(&selected, Seq(0), &fleet.linux.repo);
    assert_eq!(request.args.last().unwrap(), "held");

    assert_eq!(round(&fleet, &mut verifier), swept(2));
    let ran = ran_at(&fleet, FIX, before);
    assert_eq!(ran, [other.check.clone(), slow.check.clone()]);

    // The train has no evidence, no lease and no other change.
    assert!(evidence(&fleet, &record.pin).is_empty());
    assert_eq!(fleet.active(), record);

    // With nothing left to run at the head, the sweep of `master` gets the time.
    let next = verifier.next_candidate(&fleet.linux).unwrap().unwrap();
    assert_eq!(next.commit, fleet.world.master());
    assert!(next.pin.is_none(), "{next:?}");

    nominate(&fleet.linux, &record.pin, FIX, "TK.1").unwrap();
    let resumed = fleet.world.work.runs().len();
    assert_eq!(round(&fleet, &mut verifier), TipOutcome::TrainChecked);
    assert_eq!(
        ran_at(&fleet, FIX, resumed),
        std::slice::from_ref(&affected.check)
    );
    let mut passed = evidence(&fleet, &record.pin).remove(0).passed;
    passed.sort_by(|a, b| a.check.cmp(&b.check));
    assert_eq!(passed, [affected.key, other.key, slow.key]);
}

/// The head can change when the hold ends. A verdict counts there only for a check whose inputs
/// are the same as at the held head.
#[test]
fn a_check_that_reads_the_deferred_landings_files_is_not_reused_at_the_next_head() {
    let (fleet, record, [_, other, slow]) = held();
    let mut verifier = fleet.local();
    assert_eq!(round(&fleet, &mut verifier), swept(2));

    nominate(&fleet.linux, &record.pin, FIX, "TK.1").unwrap();
    let head = commit(NEXT);
    let mut moved = fleet.active();
    moved.pin.generation += 1;
    moved.pin.head = head.clone();
    fleet
        .db
        .lock()
        .unwrap()
        .execute(
            "UPDATE train_records SET record_json=?1 WHERE id=?2",
            rusqlite::params![
                serde_json::to_string(&moved).unwrap(),
                i64::try_from(moved.pin.train.0).unwrap()
            ],
        )
        .unwrap();
    fleet.world.git.set_tip(REF, head.clone());
    // The repair changed `src/a` and `src/slow`, so the checks that read them have new hashes.
    let (affected, changed) = (check("a", '1'), check("slow", '2'));
    assert_ne!(changed.key, slow.key);
    fleet
        .world
        .work
        .set_checks(&head, vec![affected.clone(), other, changed.clone()]);

    let before = fleet.world.work.runs().len();
    assert_eq!(round(&fleet, &mut verifier), TipOutcome::TrainChecked);
    let mut ran = ran_at(&fleet, NEXT, before);
    ran.sort();
    assert_eq!(ran, [affected.check, changed.check]);
}

/// The checks of a held train give way as a sweep does: to the train once its hold ends, and to
/// a landing's replay, such as the owner's own repair. The rest runs later.
#[test]
fn a_held_trains_checks_yield_when_the_hold_ends_and_while_a_replay_waits() {
    let (fleet, record, [_, other, _]) = held();
    let mut verifier = fleet.local();
    let mut late = check("late", '3');
    late.check = name("zeta:late");
    late.key.check = late.check.clone();
    late.family = "zeta".into();
    let work = &fleet.world.work;
    work.set_checks(&commit(FIX), vec![other.clone(), late.clone()]);

    work.replay_waits.store(true, Ordering::SeqCst);
    assert_eq!(verifier.next_candidate(&fleet.linux).unwrap(), None);
    work.replay_waits.store(false, Ordering::SeqCst);

    let (ctx, pin) = (fleet.linux.clone(), record.pin.clone());
    work.before_batches.lock().unwrap().insert(
        "zeta".into(),
        Arc::new(move || nominate(&ctx, &pin, FIX, "TK.1").unwrap()),
    );
    let before = work.runs().len();
    let ended = TipOutcome::Superseded { by: commit(FIX) };
    assert_eq!(round(&fleet, &mut verifier), ended);
    assert_eq!(ran_at(&fleet, FIX, before), [other.check]);
    let next = verifier.next_candidate(&fleet.linux).unwrap().unwrap();
    assert_eq!(next.verified_pin(), Some(&record.pin));
}
