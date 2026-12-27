//! What becomes of a train's open repair ticket when the train ships. Train 27 shipped on
//! December 22 while a finished repair of one of its failures waited on a closed ticket.

use ignite_core::config::Os;
use ignite_core::fakes::FakeClock;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::protocol::tickets::{Status, Ticket};
use ignite_core::tipround::shared::train::{Evidence, Operation as TrainOperation, Phase, Pin};
use ignite_core::traits::Clock;
use ignite_store::hub::train::repairs;
use ignite_store::hub::{open_in_memory, tickets, train};
use rusqlite::Connection;
use serde_json::json;

use super::super::train_repairs::tests::{lease, push, register, setup_on, sha, write};
use super::{HOLD_TRAIN, NEEDS_FLEET, TrainMark};
use crate::routes::dispatch::SAVED_BRANCH;
use crate::routes::dispatch::tests::{claim, post, release};
use crate::upkeep::Upkeep;
use crate::upkeep::tests::start;

const BRANCH: &str = "refs/tickets/saved";

/// Linux reports a verdict for `rust:a`, which the worker repairs, and passes `rust:b`.
/// Without a verdict for `rust:a`, the generation does not require it.
fn report(conn: &mut Connection, pin: &Pin, repaired: Option<bool>, clock: &FakeClock) {
    let key = |name: &str| ResultKey {
        check: name.parse().unwrap(),
        hash: format!("{:064x}", pin.generation).parse().unwrap(),
        platform: Some(Os::Linux),
    };
    let when = |wanted: bool| (repaired == Some(wanted)).then(|| key("rust:a"));
    let passed: Vec<_> = when(true).into_iter().chain([key("rust:b")]).collect();
    let failed: Vec<_> = when(false).into_iter().collect();
    write(conn, |tx| {
        let lease = lease(tx, pin, &TrainOperation::Verify(Os::Linux), clock.now())?;
        train::save_evidence(
            tx,
            &lease,
            &Evidence {
                pin: pin.clone(),
                platform: Os::Linux,
                policy_hash: "d".repeat(64).parse().unwrap(),
                listing_complete: true,
                required: passed.iter().chain(&failed).cloned().collect(),
                passed,
                failed,
                dropped_witnesses: Vec::new(),
                deferred: Vec::new(),
                incomplete: Vec::new(),
                failed_listings: Vec::new(),
                listing_failures: std::collections::BTreeMap::new(),
            },
            clock.now(),
        )
    });
}

fn pass(conn: &mut Connection, clock: &FakeClock) -> Vec<String> {
    clock.advance(60.0);
    let mut upkeep = Upkeep::new(None).unwrap();
    upkeep.pass(conn, clock.now()).unwrap().tickets_filed
}

fn load(conn: &Connection, id: &str) -> Ticket {
    tickets::load(conn, id).unwrap().unwrap()
}

/// `rust:a` fails in a train's first generation, and a worker claims its repair ticket.
fn claimed(clock: &FakeClock) -> (Connection, Pin, String) {
    let conn = open_in_memory().unwrap();
    register(&conn, "m-1", clock.now());
    let (mut conn, train, _) = setup_on(conn, clock.now());
    report(&mut conn, &train.pin, Some(false), clock);
    let owner = pass(&mut conn, clock).remove(0);
    let (status, reply) = post(&mut conn, "/claims", &claim(&owner, "local_a"), clock.now());
    assert_eq!(status, 200, "{reply}");
    assert!(reply.get("repair_target").is_some(), "{reply}");
    (conn, train.pin, owner)
}

/// The worker saves its repair and gives the ticket back, held until the train accepts it.
fn save(conn: &mut Connection, pin: &Pin, owner: &str, clock: &FakeClock) {
    let mut body = release(owner, "local_a");
    body["branch"] = json!(BRANCH);
    let (status, reply) = post(conn, "/release", &body, clock.now());
    assert_eq!(status, 200, "{reply}");
    let until = clock.now().plus_seconds(7200.0);
    let mark = TrainMark {
        pin: pin.clone(),
        until,
    };
    conn.execute(
        "UPDATE tickets SET defer_until = ?1, metadata = json_set(metadata, '$.hold_train', json(?2))
         WHERE id = ?3",
        [
            until.to_string(),
            serde_json::to_string(&mark).unwrap(),
            owner.to_owned(),
        ],
    )
    .unwrap();
}

/// Another repair moves the train to a second generation, in which `rust:a` has the verdict
/// `repaired`, and every check it requires passes. The train is then promoting.
fn seal(conn: &mut Connection, pin: &Pin, repaired: Option<bool>, clock: &FakeClock) -> Pin {
    write(conn, |tx| {
        let verify = lease(tx, pin, &TrainOperation::Verify(Os::Linux), clock.now())?;
        train::set_phase(tx, &verify, Phase::Repairing, clock.now())?;
        let repair = TrainOperation::Repair(sha("bbbb"));
        let (from, to) = (Some(sha("bbbb")), sha("cccc"));
        push(tx, pin, repair, from, to, clock.now())
    });
    let next = train::status(conn).unwrap().active.unwrap().pin;
    report(conn, &next, repaired, clock);
    write(conn, |tx| {
        let verify = lease(tx, &next, &TrainOperation::Verify(Os::Linux), clock.now())?;
        train::set_phase(tx, &verify, Phase::Promoting, clock.now())
    });
    next
}

/// `master` moves to the train's head.
fn ship(conn: &mut Connection, pin: &Pin, clock: &FakeClock) {
    write(conn, |tx| {
        let (from, to) = (Some(sha("aaaa")), pin.head.clone());
        push(tx, pin, TrainOperation::Promote, from, to, clock.now())
    });
}

/// The second generation never ran `rust:a`, as on train 27. The ticket waits while the train
/// could still go back to verifying, and becomes a staging ticket once the train has shipped.
#[test]
fn a_saved_repair_the_train_shipped_without_becomes_a_staging_ticket() {
    let clock = start();
    let (mut conn, pin, owner) = claimed(&clock);
    save(&mut conn, &pin, &owner, &clock);
    let before = load(&conn, &owner);
    assert!(before.labels.contains(&NEEDS_FLEET.to_owned()));

    let shipped = seal(&mut conn, &pin, None, &clock);
    pass(&mut conn, &clock);
    let promoting = load(&conn, &owner);
    assert_eq!(promoting.status, Status::Open);
    assert!(promoting.labels.contains(&repairs::LABEL.to_owned()));

    ship(&mut conn, &shipped, &clock);
    pass(&mut conn, &clock);
    let after = load(&conn, &owner);
    assert_eq!((after.status, after.priority), (Status::Open, 0));
    assert_eq!(after.defer_until, None);
    assert!(!after.metadata.contains_key(HOLD_TRAIN));
    assert_eq!(after.metadata[SAVED_BRANCH], BRANCH);
    assert_eq!(
        after.metadata["release_train"],
        before.metadata["release_train"]
    );
    for label in [repairs::LABEL, NEEDS_FLEET] {
        assert!(!after.labels.contains(&label.to_owned()), "{label}");
    }
    assert!(after.body.contains("rust:a"), "{}", after.body);
    let comments = tickets::comments(&conn, &owner).unwrap();
    assert!(comments.last().unwrap().text.contains("belongs on staging"));

    // Later passes leave the staging ticket alone, and the pool can claim it.
    pass(&mut conn, &clock);
    assert_eq!(
        tickets::comments(&conn, &owner).unwrap().len(),
        comments.len()
    );
    assert!(
        tickets::ready(&conn, clock.now())
            .unwrap()
            .iter()
            .any(|id| id.as_str() == owner)
    );
    register(&conn, "m-1", clock.now());
    let (status, brief) = post(&mut conn, "/claims", &claim(&owner, "local_b"), clock.now());
    assert_eq!(status, 200, "{brief}");
    assert!(brief.get("repair_target").is_none(), "{brief}");
    assert_eq!(brief["saved_branch"], BRANCH);
}

/// A worker still on the repair keeps its claim, and its session is told the train has shipped.
#[test]
fn a_worker_on_the_repair_is_told_that_it_now_belongs_on_staging() {
    let clock = start();
    let (mut conn, pin, owner) = claimed(&clock);
    let shipped = seal(&mut conn, &pin, None, &clock);
    ship(&mut conn, &shipped, &clock);
    register(&conn, "m-1", clock.now());
    pass(&mut conn, &clock);
    let after = load(&conn, &owner);
    assert_eq!(after.status, Status::InProgress);
    let comments = tickets::comments(&conn, &owner).unwrap();
    assert_eq!(after.metadata["tell"], comments.len());
    assert!(!after.labels.contains(&repairs::LABEL.to_owned()));
}

#[test]
fn a_repair_whose_checks_passed_at_the_shipped_head_closes() {
    let clock = start();
    let (mut conn, pin, owner) = claimed(&clock);
    save(&mut conn, &pin, &owner, &clock);
    let shipped = seal(&mut conn, &pin, Some(true), &clock);
    ship(&mut conn, &shipped, &clock);
    pass(&mut conn, &clock);
    let after = load(&conn, &owner);
    assert_eq!(after.status, Status::Closed);
    assert_eq!(after.metadata[SAVED_BRANCH], BRANCH);
}

/// The train shipped without a pass, but a switched-off check, or one that a later landing on
/// staging passed in its gate, needs no repair.
#[test]
fn a_repair_of_a_check_settled_on_staging_closes() {
    let off = "INSERT INTO checks (name, family, kind, state, check_group)
               VALUES ('rust:a', 'rust', 'regression', 'off', 'rust')";
    let landed = "INSERT INTO records (id, machine, ticket, verb, class, queued_s, wall_s, cpu_s,
                      peak_mb, ignite, at)
                  VALUES (900, 'm-1', 'LANDED', 'land', 'gate', 0, 1, 1, 1, 'test', '2099-01-01T00:00:00Z');
                  INSERT INTO results (check_name, hash, platform, outcome, machine, record, at,
                      last_lookup)
                  VALUES ('rust:a', 'new', 'linux', 'pass', 'm-1', 900, '2099-01-01T00:00:00Z',
                      '2099-01-01T00:00:00Z');
                  INSERT INTO tickets (id, title, body, type, priority, status, labels,
                      created_by, created_at, updated_at, version, landed_at, landed)
                  VALUES ('LANDED', 'Fix', '', 'bug', 2, 'closed', '[]', 'm-1',
                      '2099-01-01T00:00:00Z', '2099-01-01T00:00:00Z', 1, '2099-01-01T00:00:00Z',
                      '{\"commits\":[\"eeee\"],\"files\":[],\"note\":\"\"}')";
    for settled in [off, landed] {
        let clock = start();
        let (mut conn, pin, owner) = claimed(&clock);
        save(&mut conn, &pin, &owner, &clock);
        let shipped = seal(&mut conn, &pin, None, &clock);
        ship(&mut conn, &shipped, &clock);
        conn.execute_batch(settled).unwrap();
        pass(&mut conn, &clock);
        assert_eq!(load(&conn, &owner).status, Status::Closed, "{settled}");
    }
}
