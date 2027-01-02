use super::*;
use crate::{hub, migrate};
use ignite_core::config::Os;
use ignite_core::fakes::FakeClock;
use ignite_core::ids::{CheckName, InputHash};
use ignite_core::protocol::hub::ResultKey;
use ignite_core::protocol::tickets::Status as TicketStatus;
use ignite_core::tipround::shared::train::{
    BranchDisposition, Disposition, Evidence, Mutation, Remedy,
};
use ignite_core::traits::Clock;
use rusqlite::TransactionBehavior;
use std::sync::Barrier;

#[path = "covered_tests.rs"]
mod covered;
#[path = "renamed_tests.rs"]
mod renamed;

pub(super) const NOW: Timestamp = Timestamp::EPOCH;

fn sha(text: &str) -> Commit {
    Commit::new(text).unwrap()
}

fn group(receipt: &str) -> LandingGroup {
    LandingGroup {
        receipt: sha(receipt),
        accepted_at: NOW,
        commits: vec![sha(receipt)],
        tickets: vec![("T1".parse().unwrap(), Some("original".into()))],
        dependents: vec![],
    }
}

pub(super) fn write<T>(
    conn: &mut Connection,
    f: impl FnOnce(&Transaction<'_>) -> Result<T>,
) -> Result<T> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let result = f(&tx)?;
    tx.commit()?;
    Ok(result)
}

fn begin(tx: &Transaction<'_>) -> Result<Pin> {
    let mut bundle = group("cccc");
    bundle.commits.insert(0, sha("aaab"));
    bundle.tickets.push(("T2".parse().unwrap(), None));
    bundle.dependents.push(sha("bbbb"));
    Ok(start(
        tx,
        &sha("aaaa"),
        NOW,
        &sha("bbbb"),
        &[bundle, group("bbbb")],
        NOW,
    )?
    .pin)
}

pub(super) fn acquire(tx: &Transaction<'_>, pin: &Pin, op: &Operation) -> Result<Lease> {
    claim(
        tx,
        pin,
        op,
        &"m-1".parse().unwrap(),
        NOW,
        NOW.plus_seconds(60.0),
    )
}

fn change(
    tx: &Transaction<'_>,
    pin: &Pin,
    operation: Operation,
    old: Option<Commit>,
    target: &str,
) -> Result<Mutation> {
    Ok(Mutation {
        lease: acquire(tx, pin, &operation)?,
        operation,
        expected_ref: old,
        target: sha(target),
    })
}

fn finish(tx: &Transaction<'_>, mutation: &Mutation) -> Result<()> {
    assert_eq!(intent(tx, mutation, NOW)?, Intent::New);
    assert_eq!(
        observe(
            tx,
            &mutation.lease,
            &mutation.id(),
            Some(&mutation.target),
            NOW
        )?,
        Completion::Finalized
    );
    Ok(())
}

pub(super) fn verifying(tx: &Transaction<'_>) -> Result<Pin> {
    let pin = begin(tx)?;
    finish(tx, &change(tx, &pin, Operation::Cut, None, "bbbb")?)?;
    Ok(pin)
}

#[test]
fn upgrading_and_reopening_preserves_receipts_promotions_and_an_uncertain_push() {
    // A keeper holds the in-memory database while the hub connection closes.
    let uri = format!("file:train-{}?mode=memory&cache=shared", std::process::id());
    let _keeper = Connection::open(&uri).unwrap();
    let old = &hub::MIGRATIONS[..106];
    let mut conn = Connection::open(&uri).unwrap();
    migrate::apply(&mut conn, old).unwrap();
    // Seed a receipt written by the old hub before the train eligibility column existed.
    conn.execute(
        "INSERT INTO candidate_receipts(commit_sha,accepted_at) VALUES('bbbb',?1)",
        [NOW.to_string()],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at,product)
                  VALUES('aaaa','aaab',?1,1)",
        [NOW.to_string()],
    )
    .unwrap();
    migrate::apply(&mut conn, hub::MIGRATIONS).unwrap();
    assert_eq!(status(&conn).unwrap(), Status::default());
    let cut = write(&mut conn, |tx| {
        let pin = begin(tx)?;
        let cut = change(tx, &pin, Operation::Cut, None, "bbbb")?;
        assert_eq!(intent(tx, &cut, NOW)?, Intent::New);
        Ok(cut)
    })
    .unwrap();
    drop(conn);
    let mut conn = Connection::open(&uri).unwrap();
    migrate::apply(&mut conn, old).unwrap();
    migrate::apply(&mut conn, hub::MIGRATIONS).unwrap();
    let history: (String, String, String, bool) = conn
        .query_row(
            "SELECT r.accepted_at,p.prefix_sha,p.promoted_at,p.product
             FROM candidate_receipts r, promoted_commits p
             WHERE r.commit_sha='bbbb' AND p.commit_sha='aaaa'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .unwrap();
    assert_eq!(
        history,
        (NOW.to_string(), "aaab".into(), NOW.to_string(), true)
    );
    let pin = &cut.lease.pin;
    let saved = unfinished(&conn, pin.train).unwrap().unwrap();
    assert_eq!(saved.intent, cut);
    assert_eq!(saved.observed, None);
    let members = groups(&conn, pin.train).unwrap();
    assert_eq!(members[0].commits, [sha("aaab"), sha("cccc")]);
    assert_eq!(members[0].tickets.len(), 2);
    assert_eq!(members[0].dependents, [sha("bbbb")]);
    assert_eq!(members[1], group("bbbb"));
    assert_eq!(
        safety::oldest(&conn, false).unwrap().unwrap().accepted_at,
        NOW
    );
    hub::candidate_round::accept(&conn, &sha("dddd"), NOW.plus_seconds(1.0), true).unwrap();
    assert_eq!(groups(&conn, pin.train).unwrap(), members);
    write(&mut conn, |tx| {
        assert_eq!(intent(tx, &cut, NOW)?, Intent::Existing);
        assert_eq!(
            observe(tx, &cut.lease, &cut.id(), None, NOW)?,
            Completion::Mismatch
        );
        Ok(())
    })
    .unwrap();
    let missing = unfinished(&conn, pin.train).unwrap().unwrap();
    assert_eq!(missing.observed.unwrap().remote, None);
    assert_eq!(missing.finalized_at, None);
    assert_eq!(
        status(&conn).unwrap().active.unwrap().phase,
        Phase::Preparing
    );
}

#[test]
fn only_the_replacement_lease_may_finish_a_push_after_expiry() {
    let mut conn = hub::open_in_memory().unwrap();
    let clock = FakeClock::new(NOW);
    let push = write(&mut conn, |tx| {
        let pin = verifying(tx)?;
        let push = change(
            tx,
            &pin,
            Operation::Propagate(sha("cccc")),
            Some(sha("dddd")),
            "eeee",
        )?;
        assert_eq!(intent(tx, &push, NOW)?, Intent::New);
        Ok(push)
    })
    .unwrap();
    let peer = MachineId::new("m-2").unwrap();
    let claim_again = |tx: &Transaction<'_>| {
        claim(
            tx,
            &push.lease.pin,
            &push.operation,
            &peer,
            clock.now(),
            clock.now().plus_seconds(60.0),
        )
    };
    assert!(write(&mut conn, claim_again).is_err());
    let renewed = write(&mut conn, |tx| {
        let mut renewed = push.clone();
        renewed.lease = renew(tx, &push.lease, NOW, NOW.plus_seconds(90.0))?;
        assert!(intent(tx, &push, NOW).is_err());
        assert_eq!(intent(tx, &renewed, NOW)?, Intent::Existing);
        Ok(renewed)
    })
    .unwrap();
    clock.advance(90.0);
    assert!(write(&mut conn, |tx| intent(tx, &renewed, clock.now())).is_err());
    let now = clock.now();
    let mut retry = push.clone();
    retry.lease = write(&mut conn, claim_again).unwrap();
    assert_ne!(push.lease.serial, retry.lease.serial);
    write(&mut conn, |tx| {
        assert!(intent(tx, &push, now).is_err());
        assert!(observe(tx, &push.lease, &push.id(), Some(&push.target), now).is_err());
        let mut forged = push.lease.clone();
        forged.expires_at = retry.lease.expires_at;
        assert!(authorize(tx, &forged, now).is_err());
        assert_eq!(intent(tx, &retry, now)?, Intent::Existing);
        let mut conflict = retry.clone();
        conflict.target = sha("ffff");
        assert!(intent(tx, &conflict, now).is_err());
        assert_eq!(
            observe(tx, &retry.lease, &push.id(), Some(&sha("dddd")), now)?,
            Completion::Mismatch
        );
        assert_eq!(
            observe(tx, &retry.lease, &push.id(), Some(&push.target), now)?,
            Completion::Finalized
        );
        assert_eq!(
            observe(tx, &retry.lease, &push.id(), None, now.plus_seconds(1.0))?,
            Completion::AlreadyFinalized
        );
        assert_eq!(intent(tx, &retry, now)?, Intent::Existing);
        Ok(())
    })
    .unwrap();
    let saved = effect(&conn, &push.id()).unwrap().unwrap();
    assert_eq!(saved.intent, push);
    assert_eq!(saved.finalized_at, Some(now));
    assert_eq!(saved.observed.unwrap().remote, Some(push.target));
    assert!(unfinished(&conn, push.lease.pin.train).unwrap().is_none());
}

#[test]
fn competing_cuts_and_repairs_have_one_winner_each() {
    let path = ignite_core::test_files::temp_dir()
        .join(format!("train-race-{}.sqlite", std::process::id()));
    let mut conn = hub::open(&path).unwrap();
    let barrier = Barrier::new(2);
    let race = |pin: Option<&Pin>| {
        let compete = |target| {
            let mut peer = hub::open(&path).unwrap();
            barrier.wait();
            write(&mut peer, |tx| {
                if let Some(pin) = pin {
                    let repair = change(
                        tx,
                        pin,
                        Operation::Repair(sha(target)),
                        Some(pin.head.clone()),
                        target,
                    )?;
                    finish(tx, &repair)?;
                } else {
                    begin(tx)?;
                }
                Ok(())
            })
        };
        std::thread::scope(|scope| {
            let one = scope.spawn(|| compete("dddd"));
            let two = compete("eeee");
            let results = [one.join().unwrap(), two];
            assert_eq!(
                results.iter().filter(|r| r.is_ok()).count(),
                1,
                "{results:?}"
            );
            assert!(
                results
                    .iter()
                    .any(|r| matches!(r, Err(StoreError::Rejected(_))))
            );
        });
    };
    race(None);
    let pin = status(&conn).unwrap().active.unwrap().pin;
    write(&mut conn, |tx| {
        finish(tx, &change(tx, &pin, Operation::Cut, None, "bbbb")?)?;
        let verifier = acquire(tx, &pin, &Operation::Verify(Os::Linux))?;
        set_phase(tx, &verifier, Phase::Repairing, NOW)
    })
    .unwrap();
    race(Some(&pin));
    let next = status(&conn).unwrap().active.unwrap();
    assert_eq!(next.pin.generation, pin.generation + 1);
    assert!([sha("dddd"), sha("eeee")].contains(&next.pin.head));
    assert_eq!(next.cut, pin.head);
    assert_eq!(next.phase, Phase::Verifying);
    drop(conn);
    std::fs::remove_file(path).unwrap();
}

pub(super) fn key() -> ResultKey {
    ResultKey {
        check: CheckName::new("unit:test").unwrap(),
        hash: InputHash::new("a".repeat(64)).unwrap(),
        platform: Some(Os::Linux),
    }
}

#[test]
fn only_new_verdicts_advance_train_progress_even_when_rounds_retry_or_relist() {
    use ignite_core::tipround::shared::train::RoundOutcome;

    let mut conn = hub::open_in_memory().unwrap();
    let pin = write(&mut conn, verifying).unwrap();
    let lease = write(&mut conn, |tx| {
        acquire(tx, &pin, &Operation::Verify(Os::Linux))
    })
    .unwrap();
    let at = |s| NOW.plus_seconds(s);
    let progress =
        |conn: &Connection, now| report(conn, None, now).unwrap().unwrap().progress.remove(0);
    let error = RoundOutcome {
        pin: pin.clone(),
        platform: Os::Linux,
        started_at: NOW,
        ended_at: at(1.),
        ran: 0,
        cached: 0,
        verdicts: 0,
        error: Some("listing failed".into()),
        waiting: None,
    };
    write(&mut conn, |tx| save_round(tx, &error)).unwrap();
    let first = progress(&conn, at(1.));
    assert_eq!(first.last_round.as_ref(), Some(&error));
    assert_eq!(first.verdicts_at, None);

    let other = ResultKey {
        check: CheckName::new("unit:other").unwrap(),
        ..key()
    };
    let mut evidence = Evidence {
        pin,
        platform: Os::Linux,
        policy_hash: InputHash::new("c".repeat(64)).unwrap(),
        listing_complete: true,
        required: vec![key(), other.clone()],
        passed: vec![key()],
        failed: vec![],
        dropped_witnesses: Vec::new(),
        deferred: Vec::new(),
        incomplete: Vec::new(),
        failed_listings: Vec::new(),
        listing_failures: std::collections::BTreeMap::new(),
    };
    let pass = RoundOutcome {
        started_at: at(2.),
        ended_at: at(4.),
        ran: 1,
        verdicts: 1,
        error: None,
        waiting: None,
        ..error.clone()
    };
    write(&mut conn, |tx| {
        save_evidence(tx, &lease, &evidence, at(3.))?;
        save_round(tx, &pass)?;
        save_round(tx, &error)?;
        save_evidence(tx, &lease, &evidence, at(5.))?;
        relist_evidence(tx, &lease, &evidence, at(6.))?;
        Ok(())
    })
    .unwrap();
    let second = progress(&conn, at(7.));
    assert_eq!(second.last_round, Some(pass));
    assert_eq!(second.verdicts_at, Some(at(3.)));
    assert_eq!(second.verdicts_per_hour, 1);
    assert_eq!(second.estimated_finish, Some(at(3607.)));

    evidence.failed.push(other);
    write(&mut conn, |tx| {
        relist_evidence(tx, &lease, &evidence, at(8.))
    })
    .unwrap();
    let third = progress(&conn, at(9.));
    assert_eq!(third.verdicts_at, Some(at(8.)));
    assert_eq!(third.verdicts_per_hour, 2);
    assert_eq!(third.estimated_finish, None);
    assert_eq!(progress(&conn, at(3603.)).verdicts_per_hour, 1);
    let idle = progress(&conn, at(3608.));
    assert_eq!(idle.verdicts_per_hour, 0);
    assert_eq!(idle.verdicts_at, Some(at(8.)));
}

#[test]
fn a_repair_invalidates_old_evidence_but_keeps_the_original_deadline() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = write(&mut conn, verifying).unwrap();
    let verify = Operation::Verify(Os::Linux);
    let lease = write(&mut conn, |tx| acquire(tx, &pin, &verify)).unwrap();
    let mut report = Evidence {
        pin: pin.clone(),
        platform: Os::Linux,
        policy_hash: InputHash::new("c".repeat(64)).unwrap(),
        listing_complete: false,
        required: vec![key()],
        passed: vec![],
        failed: vec![],
        dropped_witnesses: vec![],
        deferred: Vec::new(),
        incomplete: Vec::new(),
        failed_listings: Vec::new(),
        listing_failures: std::collections::BTreeMap::new(),
    };
    write(&mut conn, |tx| save_evidence(tx, &lease, &report, NOW)).unwrap();
    let incomplete = report.clone();
    report.listing_complete = true;
    report.failed.push(key());
    write(&mut conn, |tx| {
        let peer = acquire(tx, &pin, &Operation::Verify(Os::Macos))?;
        assert!(save_evidence(tx, &peer, &report, NOW).is_err());
        save_evidence(tx, &lease, &report, NOW)?;
        assert!(save_evidence(tx, &lease, &incomplete, NOW).is_err());
        note_failure(tx, &lease, 120, NOW)?;
        note_failure(tx, &peer, 120, NOW.plus_seconds(15.0))?;
        set_blocked(tx, &lease, Some("waiting for repair".into()), NOW)?;
        Ok(())
    })
    .unwrap();
    let blocked = status(&conn).unwrap().active.unwrap();
    assert_eq!(blocked.phase, Phase::Verifying);
    assert_eq!(blocked.blocked.as_deref(), Some("waiting for repair"));
    write(&mut conn, |tx| {
        set_phase(tx, &lease, Phase::Repairing, NOW)?;
        let repair = change(
            tx,
            &pin,
            Operation::Repair(sha("cccc")),
            Some(pin.head.clone()),
            "dddd",
        )?;
        finish(tx, &repair)?;
        assert!(save_evidence(tx, &lease, &report, NOW).is_err());
        Ok(())
    })
    .unwrap();
    let next = status(&conn).unwrap().active.unwrap();
    assert_eq!(next.first_failure_at, Some(NOW));
    assert_eq!(next.defer_at, Some(NOW.plus_seconds(7200.0)));
    assert_eq!(next.escalate_at, NOW.plus_seconds(21600.0));
    assert_eq!(next.blocked, None);
    assert!(evidence(&conn, &next.pin).unwrap().is_empty());
    assert_eq!(evidence(&conn, &pin).unwrap(), [report]);
}

#[test]
fn exclusions_and_the_latest_missed_boundary_survive_reconciliation() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = write(&mut conn, verifying).unwrap();
    let mut decision = Disposition {
        pin: pin.clone(),
        source: sha("cccc"),
        train: BranchDisposition::Removed(sha("dddd")),
        staging: BranchDisposition::Retained,
        owner: "T3".parse().unwrap(),
        evidence: vec![key()],
        verified_replacement: None,
    };
    let op = Operation::Exclude(decision.source.clone());
    let boundary = NOW.plus_seconds(30.0);
    write(&mut conn, |tx| {
        let lease = acquire(tx, &pin, &op)?;
        save_disposition(tx, &lease, &decision, true, NOW)?;
        save_disposition(tx, &lease, &decision, false, NOW)?;
        let mut stale = decision.clone();
        stale.staging = BranchDisposition::Pending;
        assert!(save_disposition(tx, &lease, &stale, false, NOW).is_err());
        pending_boundary(tx, &lease, boundary, boundary)?;
        pending_boundary(tx, &lease, NOW.plus_seconds(10.0), boundary)?;
        let verify = acquire(tx, &pin, &Operation::Verify(Os::Linux))?;
        set_phase(tx, &verify, Phase::Promoting, NOW)?;
        let late = change(
            tx,
            &pin,
            Operation::Repair(sha("cccc")),
            Some(pin.head.clone()),
            "eeee",
        )?;
        assert!(intent(tx, &late, NOW).is_err());
        let mut promote = change(tx, &pin, Operation::Promote, Some(sha("aaaa")), "eeee")?;
        assert!(intent(tx, &promote, NOW).is_err());
        promote.target = pin.head.clone();
        finish(tx, &promote)?;
        assert_eq!(status(tx)?.active.unwrap().phase, Phase::Reconciling);
        let merge = change(tx, &pin, Operation::Reconcile, Some(sha("eeee")), "ffff")?;
        finish(tx, &merge)?;
        assert!(save_disposition(tx, &lease, &decision, false, NOW).is_err());
        Ok(())
    })
    .unwrap();
    let idle = status(&conn).unwrap();
    assert_eq!(idle.active, None);
    assert_eq!(idle.pending_boundary, Some(boundary));
    let next = write(&mut conn, |tx| {
        assert!(
            start(
                tx,
                &pin.head,
                NOW.plus_seconds(10.0),
                &sha("eeee"),
                &[group("eeee")],
                boundary
            )
            .is_err()
        );
        start(
            tx,
            &pin.head,
            boundary,
            &sha("eeee"),
            &[group("eeee")],
            boundary,
        )
    })
    .unwrap();
    assert_ne!(next.pin.train, pin.train);
    assert_eq!(status(&conn).unwrap().pending_boundary, None);
    assert_eq!(exclusions(&conn).unwrap(), [decision.clone()]);
    let original = decision.clone();
    decision.pin = next.pin.clone();
    decision.verified_replacement = Some(sha("eeee"));
    write(&mut conn, |tx| {
        let lease = claim(
            tx,
            &next.pin,
            &op,
            &"m-1".parse().unwrap(),
            boundary,
            boundary.plus_seconds(60.0),
        )?;
        save_disposition(tx, &lease, &decision, false, boundary)
    })
    .unwrap();
    assert!(exclusions(&conn).unwrap().is_empty());
    assert_eq!(dispositions(&conn, pin.train).unwrap(), [original]);
    assert_eq!(dispositions(&conn, next.pin.train).unwrap(), [decision]);
}

fn second_check() -> ResultKey {
    ResultKey {
        check: CheckName::new("unit:second").unwrap(),
        platform: None,
        ..key()
    }
}

fn record_fix(conn: &Connection, seq: i64, commit: &str) {
    conn.execute(
        "INSERT INTO check_fix_outcomes(close_seq,check_name,ticket,at,outcome,source,fixing_commit)
         VALUES (?1,'unit:test','T1',?2,'test-only','regression',?3)",
        params![seq, NOW.to_string(), commit],
    ).unwrap();
}

#[test]
fn conflicting_exclusion_lists_both_possible_repairs_without_choosing_one() {
    let mut conn = hub::open_in_memory().unwrap();
    let (_, lease) = conflicted_second_train(&mut conn);
    record_fix(&conn, 3, "ffff");
    let mut tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    nomination::conflicted(&mut tx, &lease, &sha("cccc"), "conflict", NOW).unwrap();
    let report = status(&tx).unwrap().active.unwrap().blocked.unwrap();
    assert!(report.contains("eeee (T1"));
    assert!(report.contains("ffff (T1"));
    assert!(report.contains("nominate cccc <receipt>"));
}

/// Train 1 excluded `cccc`, which stayed on staging, and its owner `T3` closed. Train 2's cut
/// holds `eeee`, a fix landed under another ticket, so its exclusion of `cccc` conflicts.
fn conflicted_second_train(conn: &mut Connection) -> (Pin, Lease) {
    let pin = write(conn, verifying).unwrap();
    let decision = Disposition {
        pin: pin.clone(),
        source: sha("cccc"),
        train: BranchDisposition::Removed(sha("dddd")),
        staging: BranchDisposition::Retained,
        owner: "T3".parse().unwrap(),
        evidence: vec![key(), second_check()],
        verified_replacement: None,
    };
    write(conn, |tx| {
        let lease = acquire(tx, &pin, &Operation::Exclude(sha("cccc")))?;
        save_disposition(tx, &lease, &decision, true, NOW)?;
        let verify = acquire(tx, &pin, &Operation::Verify(Os::Linux))?;
        set_phase(tx, &verify, Phase::Promoting, NOW)?;
        let mut promote = change(tx, &pin, Operation::Promote, Some(sha("aaaa")), "eeee")?;
        promote.target = pin.head.clone();
        finish(tx, &promote)?;
        finish(
            tx,
            &change(tx, &pin, Operation::Reconcile, Some(sha("eeee")), "ffff")?,
        )?;
        tx.execute(
            "INSERT INTO tickets(id,title,status,allocation,created_at,created_by,updated_at,version)
             VALUES ('T3','Original','closed',50,?1,'agent',?1,1)",
            [NOW.to_string()],
        )?;
        Ok(())
    })
    .unwrap();
    let next = write(conn, |tx| {
        let later = NOW.plus_seconds(30.0);
        let mut bundle = group("eeee");
        bundle.commits.insert(0, sha("eeed"));
        let members = [group("aaaa"), group("cccc"), bundle, group("ffff")];
        let next = start(tx, &pin.head, later, &sha("ffff"), &members, later)?;
        finish(tx, &change(tx, &next.pin, Operation::Cut, None, "ffff")?)?;
        Ok(next.pin)
    })
    .unwrap();
    let lease = write(conn, |tx| {
        acquire(tx, &next, &Operation::Exclude(sha("cccc")))
    })
    .unwrap();
    record_fix(conn, 1, "eeed");
    record_fix(conn, 2, "abcd"); // Same ticket and check, outside the cut.
    record_fix(conn, 4, "aaaa"); // Earlier in this cut.
    (next, lease)
}

fn assert_conflict_advice(conn: &Connection, record: &Record) {
    let comments = crate::hub::tickets::comments(conn, "T3").unwrap();
    assert_eq!(comments.len(), 1);
    for text in [record.blocked.as_ref().unwrap(), &comments[0].text] {
        assert!(text.contains("eeee (T1 for unit:test)"));
        assert!(text.contains("ignite train nominate cccc eeee --owner T3 --reason"));
        assert!(text.contains("unit:test (linux)"));
        assert!(text.contains("unit:second (portable)"));
        assert!(!text.contains("abcd"));
        assert!(!text.contains("aaaa"));
    }
}

#[test]
fn a_conflicting_exclusion_reopens_its_owner_and_a_nomination_needs_the_original_pass() {
    let mut conn = hub::open_in_memory().unwrap();
    let (pin, lease) = conflicted_second_train(&mut conn);
    for _ in 0..2 {
        let mut tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        nomination::conflicted(&mut tx, &lease, &sha("cccc"), "src/a conflicts", NOW).unwrap();
        tx.commit().unwrap();
    }
    let record = status(&conn).unwrap().active.unwrap();
    assert_eq!(
        record.exclusion_conflict.as_ref().unwrap().owner.as_str(),
        "T3"
    );
    assert_eq!(
        deferral::next(&conn, &record, Os::Linux, NOW).unwrap(),
        None
    );
    let owner = crate::hub::tickets::load(&conn, "T3").unwrap().unwrap();
    assert_eq!(
        (owner.status, owner.allocation),
        (TicketStatus::Open, Some(50))
    );
    assert_conflict_advice(&conn, &record);
    // The conflict holds the train at this head only, and only while it verifies or repairs.
    let holding = |conn: &Connection| nomination::holding_owner(conn).unwrap();
    assert_eq!(holding(&conn), Some("T3".parse().unwrap()));
    for (path, value) in [("$.pin.head", "abcd"), ("$.phase", "promoting")] {
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        tx.execute(
            "UPDATE train_records SET record_json=json_set(record_json,?1,?2)
             WHERE id=(SELECT max(id) FROM train_records)",
            [path, value],
        )
        .unwrap();
        assert_eq!(holding(&tx), None, "{path}");
    }

    let m = "m-1".parse().unwrap();
    let nominate = |tx: &Transaction<'_>, pin: &Pin, receipt: &str, owner: &str| {
        let remedy = Remedy::Nominate {
            source: sha("cccc"),
            receipt: sha(receipt),
            owner: owner.parse().unwrap(),
        };
        remedies::apply(tx, pin, remedy, &m, "eeee rewrote it", NOW).map(|_| ())
    };
    let mut stale = pin.clone();
    stale.generation += 1;
    write(&mut conn, |tx| {
        assert!(nominate(tx, &pin, "eeee", "T1").is_err());
        assert!(nominate(tx, &pin, "abcd", "T3").is_err());
        assert!(nominate(tx, &stale, "eeee", "T3").is_err());
        nominate(tx, &pin, "eeee", "T3")?;
        assert!(nominate(tx, &pin, "ffff", "T3").is_err());
        Ok(())
    })
    .unwrap();
    let record = status(&conn).unwrap().active.unwrap();
    assert_eq!(
        (record.exclusion_conflict.as_ref(), record.blocked.as_ref()),
        (None, None)
    );
    let after = crate::hub::tickets::load(&conn, "T3").unwrap().unwrap();
    assert_eq!(holding(&conn), None);
    assert_eq!(after.allocation, Some(50));
    assert_eq!(after.metadata, owner.metadata);
    assert_eq!(
        restoration::plan(&conn, pin.train).unwrap().rechecks(),
        [key(), second_check()]
    );

    let evidence = |passed: Vec<ResultKey>| Evidence {
        pin: pin.clone(),
        platform: Os::Linux,
        policy_hash: InputHash::new("c".repeat(64)).unwrap(),
        listing_complete: true,
        required: passed.clone(),
        passed,
        failed: vec![],
        dropped_witnesses: vec![],
        deferred: Vec::new(),
        incomplete: Vec::new(),
        failed_listings: Vec::new(),
        listing_failures: std::collections::BTreeMap::new(),
    };
    let mut other = key();
    other.check = CheckName::new("unit:other").unwrap();
    write(&mut conn, |tx| {
        assert!(restoration::verified(tx, &record, &[evidence(vec![other])]).is_err());
        assert!(restoration::verified(tx, &record, &[evidence(vec![key()])]).is_err());
        let passes = evidence(vec![key(), second_check()]);
        restoration::verified(tx, &record, std::slice::from_ref(&passes))?;
        // A second completion after a restart finds nothing left to credit.
        restoration::verified(tx, &record, &[passes])
    })
    .unwrap();
    let credited = dispositions(&conn, pin.train).unwrap();
    assert_eq!(credited.len(), 1);
    assert_eq!(credited[0].verified_replacement, Some(sha("eeee")));
    assert_eq!(credited[0].owner.as_str(), "T3");
    assert!(exclusions(&conn).unwrap().is_empty());
}

#[test]
fn a_replacement_landed_outside_a_held_cut_retires_the_train_for_the_next_cut() {
    let mut conn = hub::open_in_memory().unwrap();
    let (pin, lease) = conflicted_second_train(&mut conn);
    {
        let mut tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        nomination::conflicted(&mut tx, &lease, &sha("cccc"), "src/a conflicts", NOW).unwrap();
        tx.commit().unwrap();
    }
    let held = status(&conn).unwrap().active.unwrap();
    assert_eq!(
        held.exclusion_conflict.as_ref().unwrap().owner.as_str(),
        "T3"
    );

    // The owner lands the fix on staging after the held train was cut.
    let later = NOW.plus_seconds(7200.0);
    let mut fix = group("9999");
    fix.tickets = vec![("T3".parse().unwrap(), None)];
    fix.accepted_at = later;
    write(&mut conn, |tx| {
        restoration::landed(
            tx,
            &"T3".parse().unwrap(),
            &sha("cccc"),
            &sha("9999"),
            later,
        )
    })
    .unwrap();

    // The held train retires without shipping so the next cut can verify the replacement.
    assert!(status(&conn).unwrap().active.is_none());
    let retired = record(&conn, pin.train).unwrap().unwrap();
    assert_eq!(retired.phase, Phase::Complete);
    assert!(retired.retired);
    assert_eq!((retired.exclusion_conflict, retired.blocked), (None, None));
    assert!(latest_retired(&conn).unwrap());

    // The next train cuts from the same expected_master and puts the replacement on trial.
    let next = write(&mut conn, |tx| {
        let members = [group("aaaa"), group("cccc"), group("ffff"), fix.clone()];
        start(
            tx,
            &retired.expected_master,
            later,
            &sha("9999"),
            &members,
            later,
        )
    })
    .unwrap();
    assert_eq!(next.pin.train, TrainId(pin.train.0 + 1));
    assert!(!next.retired);
    let plan = restoration::plan(&conn, next.pin.train).unwrap();
    assert!(plan.undo.is_empty());
    assert_eq!(plan.rechecks(), [key(), second_check()]);
}
