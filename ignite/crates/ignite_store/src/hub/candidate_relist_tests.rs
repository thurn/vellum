use super::*;
use ignite_core::tipround::shared::train::{EvidenceCount, RemedyEntry};

fn keyed(name: &str, hash: char) -> ResultKey {
    ResultKey {
        check: name.parse().unwrap(),
        hash: hash.to_string().repeat(64).parse().unwrap(),
        platform: Some(Os::Linux),
    }
}

fn evidence(conn: &Connection, lease: &Lease, required: &[&ResultKey]) -> Evidence {
    Evidence {
        pin: lease.pin.clone(),
        platform: Os::Linux,
        policy_hash: policy(conn).unwrap().unwrap().train_hash(),
        listing_complete: false,
        required: required.iter().map(|&k| k.clone()).collect(),
        passed: vec![],
        failed: vec![],
        dropped_witnesses: Vec::new(),
        deferred: Vec::new(),
        incomplete: Vec::new(),
        failed_listings: Vec::new(),
        listing_failures: std::collections::BTreeMap::new(),
    }
}

/// A check whose input hash changes on the same head, as when a newly deployed Ignite lists its
/// family differently, used to stop the platform from ever reporting again on that head.
#[test]
fn a_relisting_replaces_changed_obligations_but_keeps_every_verdict() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = start(&mut conn);
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let (kept, old, new, broken) = (
        keyed("unit:kept", 'a'),
        keyed("unit:moved", 'b'),
        keyed("unit:moved", 'c'),
        keyed("unit:broken", 'd'),
    );
    let action = |evidence, relisted| Action::Evidence {
        lease: lease.clone(),
        evidence,
        relisted,
    };
    let mut first = evidence(&conn, &lease, &[&kept, &old, &broken]);
    first.passed = vec![kept.clone(), old.clone()];
    first.failed = vec![broken.clone()];
    send(&mut conn, &linux(), action(first, false), NOW).unwrap();

    let mut moved = evidence(&conn, &lease, &[&kept, &new, &broken]);
    moved.passed = vec![kept.clone()];
    moved.failed = vec![broken.clone()];
    assert!(send(&mut conn, &linux(), action(moved.clone(), false), NOW).is_err());
    let mut erased = moved.clone();
    erased.passed.clear();
    assert!(send(&mut conn, &linux(), action(erased, true), NOW).is_err());
    let mut cleared = evidence(&conn, &lease, &[&kept, &new]);
    cleared.passed = vec![kept.clone()];
    assert!(send(&mut conn, &linux(), action(cleared, true), NOW).is_err());

    send(&mut conn, &linux(), action(moved.clone(), true), NOW).unwrap();
    let saved = train::evidence(&conn, &pin).unwrap();
    assert_eq!(saved, [moved]);
}

fn remedy(pin: &Pin, remedy: Remedy, reason: &str) -> Action {
    Action::Remedy {
        pin: pin.clone(),
        remedy,
        reason: reason.into(),
    }
}

/// `ignite train relist` replaces deleting the platform's evidence row by hand, which lost every
/// verdict until the verifier reported again.
#[test]
fn an_operator_relist_keeps_the_verdicts_of_still_required_checks() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = start(&mut conn);
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let (kept, stale, broken, pending, new) = (
        keyed("unit:kept", 'a'),
        keyed("unit:stale", 'b'),
        keyed("unit:broken", 'c'),
        keyed("unit:pending", 'd'),
        keyed("unit:new", 'e'),
    );
    let mut first = evidence(&conn, &lease, &[&kept, &stale, &broken, &pending]);
    first.listing_complete = true;
    first.passed = vec![kept.clone(), stale.clone()];
    first.failed = vec![broken.clone()];
    let report = |evidence, lease: &Lease| Action::Evidence {
        lease: lease.clone(),
        evidence,
        relisted: false,
    };
    send(&mut conn, &linux(), report(first.clone(), &lease), NOW).unwrap();

    let relist = |reason| remedy(&pin, Remedy::Relist(Os::Linux), reason);
    assert!(send(&mut conn, &mac(), relist(" "), NOW).is_err());
    let windows = remedy(&pin, Remedy::Relist(Os::Windows), "no such verifier");
    assert!(send(&mut conn, &mac(), windows, NOW).is_err());
    // Any registered machine may ask, not only the platform's canonical verifier.
    send(
        &mut conn,
        &mac(),
        relist("listing changed after a deploy"),
        NOW,
    )
    .unwrap();

    let saved = train::evidence(&conn, &pin).unwrap();
    assert_eq!(saved.len(), 1);
    assert!(!saved[0].listing_complete);
    assert_eq!(
        saved[0].required,
        [kept.clone(), stale.clone(), broken.clone()]
    );
    assert_eq!(saved[0].passed, first.passed);
    assert_eq!(saved[0].failed, first.failed);
    // The round that was running when the operator asked cannot report its old reading.
    assert!(send(&mut conn, &linux(), report(first, &lease), NOW).is_err());

    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let mut next = evidence(&conn, &lease, &[&kept, &broken, &new]);
    next.listing_complete = true;
    next.passed = vec![kept.clone()];
    next.failed = vec![broken.clone()];
    let mut erased = next.clone();
    erased.passed.clear();
    let relisted = |evidence| Action::Evidence {
        lease: lease.clone(),
        evidence,
        relisted: true,
    };
    assert!(send(&mut conn, &linux(), relisted(erased), NOW).is_err());
    send(&mut conn, &linux(), relisted(next.clone()), NOW).unwrap();
    assert_eq!(train::evidence(&conn, &pin).unwrap(), [next]);

    // `ignite train show` reads counts, never the lists: a macOS generation requires over
    // 300,000 keys, and listing them made the reply larger than the CLI reads.
    let shown = send(&mut conn, &mac(), Action::Show, NOW).unwrap();
    assert!(shown.evidence.is_empty());
    assert_eq!(
        shown.evidence_counts,
        [EvidenceCount {
            pin: pin.clone(),
            platform: Os::Linux,
            listing_complete: true,
            required: 3,
            passed: 1,
            failed: vec![broken.clone()],
        }]
    );

    let (_, remedies) = train::entries(&conn, pin.train).unwrap();
    assert_eq!(
        remedies,
        [RemedyEntry {
            remedy: Remedy::Relist(Os::Linux),
            pin: pin.clone(),
            machine: mac(),
            reason: "listing changed after a deploy".into(),
            at: NOW,
        }]
    );
}

#[test]
fn an_operator_recut_starts_the_next_generation_with_empty_evidence() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = start(&mut conn);
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let passed = report(&conn, &lease, Os::Linux, true);
    send(&mut conn, &linux(), passed.clone(), NOW).unwrap();
    assert_eq!(train::evidence(&conn, &pin).unwrap().len(), 1);

    let recut = |pin: &Pin| remedy(pin, Remedy::Recut, "evidence from a broken release");
    let response = send(&mut conn, &mac(), recut(&pin), NOW).unwrap();
    let next = response.status.active.unwrap();
    assert_eq!(next.phase, Phase::Verifying);
    assert_eq!(next.pin.head, pin.head);
    assert_eq!(next.pin.generation, pin.generation + 1);
    assert!(train::evidence(&conn, &next.pin).unwrap().is_empty());
    // The earlier generation's lease is gone, and a request made before the recut cannot
    // restart the new generation.
    assert!(send(&mut conn, &linux(), passed, NOW).is_err());
    assert!(send(&mut conn, &mac(), recut(&pin), NOW).is_err());

    let (_, remedies) = train::entries(&conn, pin.train).unwrap();
    assert_eq!(remedies.len(), 1);
    assert_eq!(remedies[0].remedy, Remedy::Recut);
    assert_eq!(remedies[0].pin, pin);
    assert_eq!(remedies[0].reason, "evidence from a broken release");

    let shown = send(&mut conn, &mac(), Action::Show, NOW).unwrap();
    assert_eq!(shown.status.active.unwrap().pin, next.pin);
    assert!(shown.report.unwrap().latest.is_some());
    assert_eq!(shown.journal.len(), 1, "the cut");
    assert_eq!(shown.remedies, remedies);
}
