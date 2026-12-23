use super::super::super::train_enabled;
use super::*;

#[test]
fn activation_and_legacy_publication_are_mutually_exclusive() {
    use ignite_core::protocol::tickets::LeaseOp;
    let mut conn = hub::open_in_memory().unwrap();
    setup(&conn);
    let on = policy(&conn).unwrap().unwrap();
    let mut off = on.clone();
    off.train = None;
    let op = LeaseOp::Acquire {
        holder: "verifier".into(),
        ttl_s: 60,
        no_queue: true,
        lost: None,
        payload: Some(json!({"class":"tip", "commit":"bbbb"})),
    };
    assert!(hub::leases::apply(&mut conn, "integration", &op, "m-a", NOW).is_err());
    publish(&conn, &off).unwrap();
    assert!(!train_enabled(&conn).unwrap());
    assert!(train::status(&conn).unwrap().active.is_none());
    hub::leases::apply(&mut conn, "integration", &op, "m-a", NOW).unwrap();
    assert!(publish(&conn, &on).is_err());
    assert_eq!(policy(&conn).unwrap(), Some(off));
    hub::leases::apply(
        &mut conn,
        "integration",
        &LeaseOp::Release {
            holder: "verifier".into(),
            if_revision: None,
        },
        "m-a",
        NOW,
    )
    .unwrap();
    publish(&conn, &on).unwrap();
    assert!(
        send(&mut conn, &linux(), poll(Os::Linux, "aaaa", &["bbbb"]), NOW)
            .unwrap()
            .status
            .active
            .is_some()
    );
}

#[test]
fn rollback_revokes_a_sealed_head_and_requires_a_current_canonical_snapshot() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = start(&mut conn);
    for (writer, os) in [(linux(), Os::Linux), (mac(), Os::Macos)] {
        let lease = claim(&mut conn, &writer, &pin, Operation::Verify(os), NOW);
        let evidence = report(&conn, &lease, os, true);
        send(&mut conn, &writer, evidence, NOW).unwrap();
    }
    let lease = claim(&mut conn, &linux(), &pin, Operation::Promote, NOW);
    let enabled = policy(&conn).unwrap().unwrap();
    let mut disabled = enabled.clone();
    disabled.train = None;
    publish(&conn, &disabled).unwrap();
    let stale = Action::Intent(Mutation {
        lease,
        operation: Operation::Promote,
        expected_ref: Some(sha("aaaa")),
        target: pin.head,
    });
    assert!(send(&mut conn, &linux(), stale, NOW).is_err());
    let old = poll(Os::Linux, "aaaa", &[]);
    assert!(
        send(&mut conn, &linux(), old, NOW)
            .unwrap()
            .status
            .active
            .is_some()
    );
    let fresh = poll(Os::Linux, "aaaa", &["bbbb"]);
    assert!(send(&mut conn, &mac(), fresh.clone(), NOW).is_err());
    assert!(
        send(&mut conn, &linux(), fresh, NOW)
            .unwrap()
            .status
            .active
            .is_none()
    );
    publish(&conn, &disabled).unwrap();
    assert_eq!(train::status(&conn).unwrap().rollback, Some(Rollback::Safe));
    assert_eq!(policy(&conn).unwrap(), Some(disabled));
    publish(&conn, &enabled).unwrap();
    accept(&conn, &sha("dddd"), NOW.plus_seconds(1.), false).unwrap();
    let next = send(
        &mut conn,
        &linux(),
        poll(Os::Linux, "cccc", &["dddd"]),
        NOW.plus_seconds(2.),
    )
    .unwrap();
    assert_eq!(next.status.active.unwrap().expected_master, sha("cccc"));
}

#[test]
fn old_readers_receive_no_selection_and_incompatible_writers_cannot_take_over() {
    #[derive(serde::Deserialize)]
    struct OldReply {
        selected: Option<Commit>,
        serial: Option<u64>,
    }
    let mut conn = hub::open_in_memory().unwrap();
    let pin = start(&mut conn);
    let mut policy = policy(&conn).unwrap().unwrap();
    let mut missing = policy.clone();
    missing
        .candidate
        .canonical_hosts
        .insert(Os::Linux, "absent".into());
    assert!(publish(&conn, &missing).is_err());
    let claim = Action::Claim {
        pin: pin.clone(),
        operation: Operation::Verify(Os::Linux),
    };
    let wrong = Command::Train(Box::new(Request {
        version: VERSION + 1,
        action: claim.clone(),
    }));
    assert!(apply_by(&mut conn, &linux(), &wrong, NOW).is_err());
    let legacy = json!({"machine":"m-a","version":"old","workers":[]});
    let beat: ignite_core::protocol::hub::VersionedHeartbeat<_> =
        serde_json::from_value(legacy).unwrap();
    hub::fleet::heartbeat_with_version(&mut conn, &beat.heartbeat, beat.train_version, NOW)
        .unwrap();
    assert!(publish(&conn, &policy).is_err());
    assert!(send(&mut conn, &linux(), claim.clone(), NOW).is_err());
    conn.execute("UPDATE machines SET train_version=?1", [VERSION])
        .unwrap();
    conn.execute("UPDATE machines SET replaced_by='m-b' WHERE id='m-a'", [])
        .unwrap();
    assert!(send(&mut conn, &linux(), claim, NOW).is_err());
    policy.train = None;
    publish(&conn, &policy).unwrap();
    let reply = apply_by(&mut conn, &mac(), &Command::Recovery, NOW).unwrap();
    assert_eq!(
        reply.draining.as_ref().unwrap().train_version,
        Some(VERSION)
    );
    let old: OldReply = serde_json::from_value(json!(reply)).unwrap();
    assert!(old.selected.is_none() && old.serial.is_none());
    policy.train_version = None;
    assert!(publish(&conn, &policy).is_err());
    assert_eq!(train::status(&conn).unwrap().active.unwrap().pin, pin);
}

#[test]
fn a_continuous_verifier_cannot_take_the_lease_while_a_disabled_train_drains() {
    use ignite_core::protocol::tickets::LeaseOp;
    let mut conn = hub::open_in_memory().unwrap();
    start(&mut conn);
    let mut disabled = policy(&conn).unwrap().unwrap();
    disabled.train = None;
    publish(&conn, &disabled).unwrap();
    assert!(matches!(
        train::status(&conn).unwrap().rollback,
        Some(Rollback::Blocked(_))
    ));
    // Both the legacy master push and the legacy staging revert take this
    // lease, so refusing it keeps a second promotion authority out.
    let op = LeaseOp::Acquire {
        holder: "verifier".into(),
        ttl_s: 60,
        no_queue: true,
        lost: None,
        payload: Some(json!({"class":"tip", "commit":"bbbb"})),
    };
    assert!(hub::leases::apply(&mut conn, "integration", &op, "m-a", NOW).is_err());
}
