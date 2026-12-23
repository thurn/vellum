//! A canonical train verifier backs off after a zero-run, zero-verdict round on an unchanged
//! head, yields to a `master` sweep while waiting on repair, and wakes promptly when the head,
//! generation, or repair state changes.

use super::*;
use ignite_core::traits::Clock;
use ignite_hub::upkeep::Upkeep;

fn unlisted_other() -> Unlisted {
    Unlisted {
        name: name("other:listing"),
        family: "other".into(),
        platforms: vec![Os::Linux],
        reportable: true,
        message: "temporarily unavailable".into(),
    }
}

/// Builds a two-platform train in `Phase::Verifying` where Linux has one failing check and one
/// unlisted family, the deadline has passed so `first_failure_at` is set, and upkeep has filed
/// an open repair ticket. Round 1 ran checks (`ran > 0`) and ended `Waiting`; the train stays
/// in `Phase::Verifying` with the repair ticket open.
fn waiting_with_open_repair(sweep_deferred: bool) -> (Fleet, TipVerifier, Pin) {
    let mut fleet = Fleet::new();
    for ctx in [&mut fleet.linux, &mut fleet.windows] {
        ctx.config.train.repair_after_verdicts = true;
        ctx.config.train.deadline_minutes = 10;
        ctx.config.train.sweep_deferred = sweep_deferred;
    }
    {
        let mut policy = Policy::from_config(&fleet.linux.config);
        policy.train_platforms = [Os::Linux, Os::Windows].into();
        candidate_round::publish(&fleet.db.lock().unwrap(), &policy).unwrap();
    }
    fleet.receipts();
    let tip = commit(CUT);
    let mut failing = check("fails", 'a');
    failing.reuse = false;
    let mut passing = check("passes", 'b');
    passing.reuse = false;
    let mut win_failing = check("win_fails", 'c');
    win_failing.key.platform = Some(Os::Windows);
    win_failing.reuse = false;
    fleet
        .world
        .work
        .set_checks(&tip, vec![failing.clone(), passing, win_failing.clone()]);
    fleet
        .world
        .work
        .set_outcome(&tip, &failing.check, Outcome::Fail);
    fleet
        .world
        .work
        .set_outcome(&tip, &win_failing.check, Outcome::Fail);
    fleet
        .world
        .work
        .unlisted
        .lock()
        .unwrap()
        .insert(tip.clone(), vec![unlisted_other()]);

    let mut verifier = fleet.local();
    let first = verifier.round(&fleet.linux, 0).unwrap().unwrap();
    assert!(matches!(first.1, TipOutcome::Waiting { .. }), "{first:?}");
    // Pass the train deadline so Windows's failing evidence opens the repair window while
    // `record.phase` stays `Phase::Verifying` (Linux still waits on the unlisted family).
    fleet.world.clock.advance(11.0 * 60.0);
    let peer = fleet.peer().round(&fleet.windows, 0).unwrap().unwrap();
    assert!(matches!(peer.1, TipOutcome::Failed { .. }), "{peer:?}");
    let record = fleet.active();
    assert_eq!(record.phase, Phase::Verifying);
    assert!(record.first_failure_at.is_some(), "{record:?}");

    // Upkeep files the open repair ticket while the train stays in `Phase::Verifying`.
    let tickets = Upkeep::new(None)
        .unwrap()
        .pass(&mut fleet.db.lock().unwrap(), fleet.world.clock.now())
        .unwrap()
        .tickets_filed;
    assert_eq!(tickets.len(), 1, "{tickets:?}");
    (fleet, verifier, record.pin)
}

/// After round 1 opens a repair ticket and leaves an unlisted family waiting, round 2 runs zero
/// checks with no new verdicts on the unchanged head. The verifier backs off exponentially
/// instead of repeating 0-run rounds, and clears backoff once a round makes progress.
#[test]
fn zero_run_train_round_backs_off_while_repair_is_open() {
    let (fleet, mut verifier, pin) = waiting_with_open_repair(false);
    let runs_before = fleet.world.work.runs().len();

    // Round 2 sees all listed checks already settled in hub evidence: 0 checks run, 0 new verdicts.
    let second = verifier.round(&fleet.linux, 0).unwrap().unwrap();
    assert!(matches!(second.1, TipOutcome::Waiting { .. }), "{second:?}");
    assert_eq!(fleet.world.work.runs().len(), runs_before);
    let recorded: String = fleet
        .db
        .lock()
        .unwrap()
        .query_row(
            "SELECT json_extract(outcome_json, '$.waiting') FROM train_round_log
             ORDER BY ended_at DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(recorded, "listings of [other]; checks of []");

    // Immediately after the 0-run round, the verifier backs off instead of selecting the pin again.
    assert_eq!(verifier.next_candidate(&fleet.linux).unwrap(), None);

    // Just before the 5-minute backoff expires, it still stays backed off.
    fleet.world.clock.advance(299.0);
    assert_eq!(verifier.next_candidate(&fleet.linux).unwrap(), None);

    // Once 5 minutes elapse, it retries; a second consecutive 0-run round doubles backoff to 10 min.
    fleet.world.clock.advance(1.0);
    let retry = verifier.next_candidate(&fleet.linux).unwrap().unwrap();
    assert_eq!(retry.pin.as_ref(), Some(&pin));
    let third = verifier.round(&fleet.linux, 0).unwrap().unwrap();
    assert!(matches!(third.1, TipOutcome::Waiting { .. }), "{third:?}");
    assert_eq!(fleet.world.work.runs().len(), runs_before);

    fleet.world.clock.advance(599.0);
    assert_eq!(verifier.next_candidate(&fleet.linux).unwrap(), None);
    fleet.world.clock.advance(1.0);
    assert_eq!(
        verifier
            .next_candidate(&fleet.linux)
            .unwrap()
            .and_then(|s| s.pin),
        Some(pin)
    );
}

/// While backed off on a zero-run train round, a canonical verifier with `sweep_deferred` yields
/// to a `master` sweep (without the sweep being preempted by the same backed-off generation),
/// and wakes promptly when repair state, generation, or head changes.
#[test]
fn zero_run_train_round_yields_to_master_sweep_and_wakes_on_state_change() {
    let (fleet, mut verifier, pin) = waiting_with_open_repair(true);
    let master = fleet.world.master();
    let deferred = check("deferred", 'd');
    fleet.world.work.set_checks(&master, vec![deferred.clone()]);

    // Round 2 runs 0 checks with 0 new verdicts and enters backoff.
    let second = verifier.round(&fleet.linux, 0).unwrap().unwrap();
    assert!(matches!(second.1, TipOutcome::Waiting { .. }), "{second:?}");

    // With `sweep_deferred` enabled, the verifier yields to the `master` sweep instead of
    // repeating the backed-off train round.
    let next = verifier.next_candidate(&fleet.linux).unwrap().unwrap();
    assert_eq!(next.commit, master);
    assert!(next.pin.is_none(), "{next:?}");

    // The sweep runs to completion without being preempted by `train_waiting` for the same
    // backed-off generation.
    let swept = verifier.round(&fleet.linux, 0).unwrap().unwrap();
    assert_eq!(
        swept,
        (
            master,
            TipOutcome::Swept {
                ran: 1,
                failed: vec![]
            }
        )
    );
    // After `master` is swept, the backed-off train still does not spin.
    assert_eq!(verifier.next_candidate(&fleet.linux).unwrap(), None);

    // 1. Repair state change (`defer_at` updated) wakes verification immediately.
    {
        let mut updated = fleet.active();
        let next_defer = updated
            .defer_at
            .unwrap_or_else(|| fleet.world.clock.now())
            .plus_seconds(1800.0);
        updated.defer_at = Some(next_defer);
        let json = serde_json::to_string(&updated).unwrap();
        let conn = fleet.db.lock().unwrap();
        conn.execute(
            "UPDATE train_records SET record_json = ?1 WHERE id = ?2",
            rusqlite::params![json, i64::try_from(updated.pin.train.0).unwrap()],
        )
        .unwrap();
    }
    let woke_repair = verifier.next_candidate(&fleet.linux).unwrap().unwrap();
    assert_eq!(woke_repair.pin.as_ref(), Some(&pin));

    // Another 0-run round backs off on the updated repair state.
    let after_repair = verifier.round(&fleet.linux, 0).unwrap().unwrap();
    assert!(
        matches!(after_repair.1, TipOutcome::Waiting { .. }),
        "{after_repair:?}"
    );
    assert_eq!(verifier.next_candidate(&fleet.linux).unwrap(), None);

    // 2. Generation change on the same head wakes verification immediately.
    candidate_round::accept_catches(
        &fleet.db.lock().unwrap(),
        &pin.head,
        &[name("unit:missing")],
        fleet.world.clock.now(),
    )
    .unwrap();
    let gen2 = fleet.active().pin;
    assert_eq!(gen2.head, pin.head);
    assert!(gen2.generation > pin.generation);
    let woke_gen = verifier.next_candidate(&fleet.linux).unwrap().unwrap();
    assert_eq!(woke_gen.pin.as_ref(), Some(&gen2));

    // Back off on generation 2 (with its checks already cached, or still waiting on unlisted).
    let gen2_first = verifier.round(&fleet.linux, 0).unwrap().unwrap();
    assert!(
        matches!(gen2_first.1, TipOutcome::Waiting { .. }),
        "{gen2_first:?}"
    );
    let gen2_idle = verifier.round(&fleet.linux, 0).unwrap().unwrap();
    assert!(
        matches!(gen2_idle.1, TipOutcome::Waiting { .. }),
        "{gen2_idle:?}"
    );
    assert_eq!(verifier.next_candidate(&fleet.linux).unwrap(), None);

    // 3. Head change (new generation on a repaired head) wakes verification immediately.
    let repaired = commit("cccc009");
    fleet.world.git.set_tip(REF, repaired.clone());
    {
        let mut updated = fleet.active();
        updated.pin.generation = gen2.generation + 1;
        updated.pin.head = repaired.clone();
        let json = serde_json::to_string(&updated).unwrap();
        let conn = fleet.db.lock().unwrap();
        conn.execute(
            "UPDATE train_records SET record_json = ?1 WHERE id = ?2",
            rusqlite::params![json, i64::try_from(updated.pin.train.0).unwrap()],
        )
        .unwrap();
    }
    let gen3 = fleet.active().pin;
    assert_eq!(gen3.head, repaired);
    let woke_head = verifier.next_candidate(&fleet.linux).unwrap().unwrap();
    assert_eq!(woke_head.pin.as_ref(), Some(&gen3));
}
