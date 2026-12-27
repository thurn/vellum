//! The queue of portable batches that canonical hosts and `[train] helpers` lease.

use super::*;
use crate::hub::open_in_memory;
use ignite_core::protocol::hub::TipClaim;
use ignite_core::tipround::shared::train::portable::{Batch, LEASE_SECONDS};

fn helper() -> MachineId {
    "m-c".parse().unwrap()
}

/// A verifying train whose policy names `helpers`, with machine `c` registered.
fn helped(conn: &mut Connection, helpers: &[&str]) -> Pin {
    let pin = start(conn);
    conn.execute(
        "INSERT INTO machines(id, name, os, cores, memory_mb, version, last_seen) VALUES
        ('m-c','c','macos',8,8192,'x',?1)",
        [NOW.to_string()],
    )
    .unwrap();
    let mut policy = policy(conn).unwrap().unwrap();
    policy.train.as_mut().unwrap().helpers = helpers.iter().map(|h| (*h).to_owned()).collect();
    publish(conn, &policy).unwrap();
    pin
}

fn batch(family: &str, batch: u32, rank: u32) -> Batch {
    Batch {
        family: family.into(),
        batch,
        rank,
        checks: vec![ResultKey {
            check: format!("{family}:{batch}").parse().unwrap(),
            hash: "ac".repeat(32).parse().unwrap(),
            platform: None,
        }],
    }
}

fn take(conn: &mut Connection, machine: &MachineId, now: Timestamp) -> Option<(String, u32)> {
    let reply = send(
        conn,
        machine,
        Action::PortableTake {
            families: vec!["unit".into(), "lint".into()],
        },
        now,
    )
    .unwrap();
    let grant = reply.portable.unwrap().granted?;
    Some((grant.batch.family, grant.batch.batch))
}

fn owner_claims(conn: &mut Connection, lease: &Lease, batch: u32, now: Timestamp) -> bool {
    let claim = TipClaim {
        commit: lease.pin.head.clone(),
        family: "unit".into(),
        batch,
        machine: linux(),
        sole: true,
    };
    let action = Action::Batch {
        lease: lease.clone(),
        claim,
    };
    send(conn, &linux(), action, now)
        .unwrap()
        .batch
        .unwrap()
        .granted
}

#[test]
fn the_owner_and_a_helper_split_the_queue_in_run_order() {
    let mut conn = open_in_memory().unwrap();
    let pin = helped(&mut conn, &["c"]);
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let queue = Action::PortableQueue {
        lease: lease.clone(),
        batches: vec![
            batch("unit", 0, 1),
            batch("unit", 1, 2),
            batch("lint", 0, 0),
        ],
    };
    send(&mut conn, &linux(), queue, NOW).unwrap();
    // The helper is handed the batch first in run order, whatever its family.
    assert_eq!(take(&mut conn, &helper(), NOW), Some(("lint".into(), 0)));
    assert!(owner_claims(&mut conn, &lease, 0, NOW));
    // A helper that asks again while it holds a batch resumes that batch.
    assert_eq!(take(&mut conn, &helper(), NOW), Some(("lint".into(), 0)));
    let done = Action::PortableDone {
        pin: pin.clone(),
        family: "lint".into(),
        batch: 0,
    };
    let open = send(&mut conn, &helper(), done, NOW)
        .unwrap()
        .portable
        .unwrap()
        .open;
    assert_eq!(open, 2);
    // The owner does not run again a batch a helper has finished, unless its next round
    // queues it again because a check of it still has no stored result.
    let claim_lint = |conn: &mut Connection| {
        let claim = TipClaim {
            commit: lease.pin.head.clone(),
            family: "lint".into(),
            batch: 0,
            machine: linux(),
            sole: false,
        };
        let action = Action::Batch {
            lease: lease.clone(),
            claim,
        };
        send(conn, &linux(), action, NOW)
            .unwrap()
            .batch
            .unwrap()
            .granted
    };
    assert!(!claim_lint(&mut conn));
    let again = Action::PortableQueue {
        lease: lease.clone(),
        batches: vec![batch("lint", 0, 0)],
    };
    send(&mut conn, &linux(), again, NOW).unwrap();
    assert!(claim_lint(&mut conn));
    assert_eq!(take(&mut conn, &helper(), NOW), Some(("unit".into(), 1)));
    // The owner is refused the batch the helper holds, and its claim of the next batch of the
    // family marks the earlier one done.
    assert!(!owner_claims(&mut conn, &lease, 1, NOW));
    assert_eq!(take(&mut conn, &mac(), NOW), None);
}

#[test]
fn a_lapsed_helper_lease_returns_its_batch_and_cannot_be_renewed() {
    let mut conn = open_in_memory().unwrap();
    let pin = helped(&mut conn, &["c"]);
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let queue = Action::PortableQueue {
        lease: lease.clone(),
        batches: vec![batch("unit", 0, 0)],
    };
    send(&mut conn, &linux(), queue, NOW).unwrap();
    assert_eq!(take(&mut conn, &helper(), NOW), Some(("unit".into(), 0)));
    let renew = || Action::PortableRenew {
        pin: pin.clone(),
        family: "unit".into(),
        batch: 0,
    };
    let renewed = send(&mut conn, &helper(), renew(), NOW.plus_seconds(300.0)).unwrap();
    let expires = renewed.portable.unwrap().granted.unwrap().expires_at;
    assert_eq!(expires, NOW.plus_seconds(300.0 + LEASE_SECONDS));
    assert!(!owner_claims(
        &mut conn,
        &lease,
        0,
        expires.plus_seconds(-1.0)
    ));
    let lease = claim(
        &mut conn,
        &linux(),
        &pin,
        Operation::Verify(Os::Linux),
        expires,
    );
    assert!(owner_claims(&mut conn, &lease, 0, expires));
    assert!(send(&mut conn, &helper(), renew(), expires).is_err());
}

#[test]
fn without_helpers_or_outside_the_roster_no_batch_is_shared() {
    let mut conn = open_in_memory().unwrap();
    let pin = helped(&mut conn, &[]);
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let taken = send(
        &mut conn,
        &helper(),
        Action::PortableTake {
            families: vec!["unit".into()],
        },
        NOW,
    );
    assert!(taken.is_err());
    // An owner that queues nothing claims its batches as ordinary tip claims.
    assert!(owner_claims(&mut conn, &lease, 0, NOW));

    let mut conn = open_in_memory().unwrap();
    helped(&mut conn, &["b"]);
    assert!(take_fails(&mut conn, &helper()));
}

fn take_fails(conn: &mut Connection, machine: &MachineId) -> bool {
    send(
        conn,
        machine,
        Action::PortableTake {
            families: vec!["unit".into()],
        },
        NOW,
    )
    .is_err()
}

/// While a train verifies, a machine without its lease cannot claim a batch at the train's head,
/// but a deferred sweep's claim at the shipped `master` is granted, to a helper as to a
/// canonical host. Until December 17 the hub refused every claim while the train policy was on,
/// so no sweep ever ran a check.
#[test]
fn a_sweep_claims_master_batches_while_a_train_verifies() {
    let mut conn = open_in_memory().unwrap();
    let pin = helped(&mut conn, &["c"]);
    let at = |commit: &Commit, machine: MachineId| TipClaim {
        commit: commit.clone(),
        family: "rust".into(),
        batch: 0,
        machine,
        sole: false,
    };
    let refused = tips::claim(&conn, &at(&pin.head, helper()), NOW);
    assert!(
        matches!(&refused, Err(StoreError::Rejected(reason)) if reason.contains("verifier lease")),
        "{refused:?}"
    );
    let master = sha("aaaa");
    assert!(
        tips::claim(&conn, &at(&master, helper()), NOW)
            .unwrap()
            .granted
    );
    // The batch is the helper's, so the canonical host leaves it.
    assert!(
        !tips::claim(&conn, &at(&master, mac()), NOW)
            .unwrap()
            .granted
    );
}

#[test]
fn renewing_a_pair_keeps_both_batches_open_and_leaves_the_rest_to_helpers() {
    let mut conn = open_in_memory().unwrap();
    let pin = helped(&mut conn, &["c"]);
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let queue = Action::PortableQueue {
        lease: lease.clone(),
        batches: (0..3).map(|n| batch("unit", n, n)).collect(),
    };
    send(&mut conn, &linux(), queue, NOW).unwrap();
    assert!(owner_claims(&mut conn, &lease, 0, NOW));
    let pair = |current, next| Action::BatchPair {
        lease: lease.clone(),
        claim: TipClaim {
            commit: pin.head.clone(),
            family: "unit".into(),
            batch: current,
            machine: linux(),
            sole: false,
        },
        next,
    };
    for _ in 0..2 {
        assert!(
            send(&mut conn, &linux(), pair(0, 1), NOW)
                .unwrap()
                .batch
                .unwrap()
                .granted
        );
    }
    assert_eq!(take(&mut conn, &helper(), NOW), Some(("unit".into(), 2)));
    assert!(owner_claims(&mut conn, &lease, 1, NOW));
    assert!(!owner_claims(&mut conn, &lease, 0, NOW));
    assert!(
        !send(&mut conn, &linux(), pair(1, 2), NOW)
            .unwrap()
            .batch
            .unwrap()
            .granted
    );
    assert!(owner_claims(&mut conn, &lease, 1, NOW));
}

#[test]
fn a_new_slice_refreshes_free_batches_and_preserves_a_helpers_live_work() {
    let mut conn = open_in_memory().unwrap();
    let pin = helped(&mut conn, &["c"]);
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let publish_batch = |conn: &mut Connection, name: &str, now| {
        let mut work = batch("unit", 0, 0);
        work.checks[0].check = name.parse().unwrap();
        let queue = Action::PortableQueue {
            lease: lease.clone(),
            batches: vec![work],
        };
        send(conn, &linux(), queue, now).unwrap();
    };
    let assigned = |conn: &mut Connection, now| {
        let action = Action::PortableTake { families: vec![] };
        let reply = send(conn, &helper(), action, now).unwrap();
        reply.portable.unwrap().granted.unwrap().batch.checks[0]
            .check
            .to_string()
    };
    publish_batch(&mut conn, "unit:first", NOW);
    assert_eq!(assigned(&mut conn, NOW), "unit:first");
    publish_batch(&mut conn, "unit:second", NOW);
    assert_eq!(assigned(&mut conn, NOW), "unit:first");
    let done = Action::PortableDone {
        pin: pin.clone(),
        family: "unit".into(),
        batch: 0,
    };
    send(&mut conn, &helper(), done, NOW).unwrap();
    publish_batch(&mut conn, "unit:second", NOW);
    assert_eq!(assigned(&mut conn, NOW), "unit:second");
}
