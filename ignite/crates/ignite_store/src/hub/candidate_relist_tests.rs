use super::*;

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
