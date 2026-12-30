//! The ticket service's lease behavior (`project-state.ts` and its tests), ported.

use rusqlite::Connection;
use serde_json::json;

use super::*;
use crate::hub::batch::{self, BatchOutcome};
use crate::hub::{feed, open_in_memory};
use ignite_core::protocol::tickets::{BatchRequest, Operation as Edit, TicketFields};

const START: Timestamp = Timestamp::from_millis(1_800_000_000_000);

fn acquire(holder: &str, ttl_s: u64) -> LeaseOp {
    LeaseOp::Acquire {
        holder: holder.to_owned(),
        ttl_s,
        payload: None,
        no_queue: false,
        lost: None,
    }
}

fn release(holder: &str) -> LeaseOp {
    LeaseOp::Release {
        holder: holder.to_owned(),
        if_revision: None,
    }
}

fn held(reply: LeaseReply) -> Lease {
    match reply {
        LeaseReply::Held(lease) => lease,
        LeaseReply::Busy(busy) => panic!("busy: {busy:?}"),
    }
}

fn busy(reply: LeaseReply) -> LeaseBusy {
    match reply {
        LeaseReply::Busy(busy) => busy,
        LeaseReply::Held(lease) => panic!("held: {lease:?}"),
    }
}

#[test]
fn a_holder_acquires_renews_and_releases() {
    let mut conn = open_in_memory().unwrap();
    let lease = held(apply(&mut conn, "staging", &acquire("s1", 60), "m-1", START).unwrap());
    assert_eq!(lease.expires_at, START.plus_seconds(60.0));
    assert_eq!(lease.payload, json!({}));
    let renew = LeaseOp::Renew {
        holder: "s1".to_owned(),
        ttl_s: 120,
        payload: Some(json!({"revision": "r2"})),
        if_revision: None,
    };
    let later = START.plus_seconds(30.0);
    let renewed = held(apply(&mut conn, "staging", &renew, "m-1", later).unwrap());
    assert_eq!(renewed.expires_at, later.plus_seconds(120.0));
    assert_eq!(list(&conn, later).unwrap(), std::slice::from_ref(&renewed));
    let released = held(apply(&mut conn, "staging", &release("s1"), "m-1", later).unwrap());
    assert_eq!(released.expires_at, later);
    assert!(list(&conn, later).unwrap().is_empty());
}

#[test]
fn another_holder_queues_in_order_and_the_head_takes_the_released_lease() {
    let mut conn = open_in_memory().unwrap();
    held(apply(&mut conn, "staging", &acquire("owner", 300), "m-1", START).unwrap());
    let first = busy(apply(&mut conn, "staging", &acquire("a", 300), "m-2", START).unwrap());
    assert_eq!(first.holder.as_deref(), Some("owner"));
    assert_eq!(first.position, Some(1));
    let second = busy(apply(&mut conn, "staging", &acquire("b", 300), "m-2", START).unwrap());
    assert_eq!(second.position, Some(2));
    let again = busy(apply(&mut conn, "staging", &acquire("a", 300), "m-2", START).unwrap());
    assert_eq!(again.position, Some(1), "a retry keeps its place");

    // The owner releases with people waiting: the lease stays, expired, for the head.
    held(apply(&mut conn, "staging", &release("owner"), "m-1", START).unwrap());
    let jumped = busy(apply(&mut conn, "staging", &acquire("b", 300), "m-2", START).unwrap());
    assert_eq!(
        jumped.position,
        Some(2),
        "only the head may take a free lease"
    );
    let taken = held(apply(&mut conn, "staging", &acquire("a", 300), "m-2", START).unwrap());
    assert_eq!(taken.holder, "a");
    let waiting: Vec<&str> = taken.waiters.iter().map(|w| w.holder.as_str()).collect();
    assert_eq!(waiting, ["b"]);
}

#[test]
fn no_queue_answers_busy_without_joining() {
    let mut conn = open_in_memory().unwrap();
    held(apply(&mut conn, "tip", &acquire("owner", 60), "m-1", START).unwrap());
    let op = LeaseOp::Acquire {
        holder: "other".to_owned(),
        ttl_s: 60,
        payload: None,
        no_queue: true,
        lost: None,
    };
    let answer = busy(apply(&mut conn, "tip", &op, "m-2", START).unwrap());
    assert_eq!(
        (answer.position, answer.seq),
        (None, Some(feed::current(&conn).unwrap()))
    );
    assert!(list(&conn, START).unwrap()[0].waiters.is_empty());
}

#[test]
fn a_waiter_that_stops_retrying_drops_out_and_an_expired_lease_is_free() {
    let mut conn = open_in_memory().unwrap();
    held(apply(&mut conn, "staging", &acquire("owner", 300), "m-1", START).unwrap());
    busy(
        apply(
            &mut conn,
            "staging",
            &acquire("abandoned", 300),
            "m-2",
            START,
        )
        .unwrap(),
    );
    let later = START.plus_seconds(WAITER_SECONDS + 1.0);
    assert!(list(&conn, later).unwrap()[0].waiters.is_empty());
    let expired = START.plus_seconds(301.0);
    let taken = held(apply(&mut conn, "staging", &acquire("next", 300), "m-3", expired).unwrap());
    assert_eq!(taken.holder, "next");
}

#[test]
fn renew_and_release_need_the_holder_and_the_expected_revision() {
    let mut conn = open_in_memory().unwrap();
    let op = LeaseOp::Acquire {
        holder: "owner".to_owned(),
        ttl_s: 60,
        payload: Some(json!({"revision": "r1"})),
        no_queue: false,
        lost: None,
    };
    held(apply(&mut conn, "run", &op, "m-1", START).unwrap());
    let stranger = busy(apply(&mut conn, "run", &release("stranger"), "m-1", START).unwrap());
    assert_eq!(stranger.holder.as_deref(), Some("owner"));
    let elsewhere = busy(apply(&mut conn, "run", &release("owner"), "m-2", START).unwrap());
    assert_eq!(
        elsewhere.holder.as_deref(),
        Some("owner"),
        "the machine is part of the holder"
    );
    let stale = LeaseOp::Release {
        holder: "owner".to_owned(),
        if_revision: Some("r0".to_owned()),
    };
    busy(apply(&mut conn, "run", &stale, "m-1", START).unwrap());
    let current = LeaseOp::Release {
        holder: "owner".to_owned(),
        if_revision: Some("r1".to_owned()),
    };
    held(apply(&mut conn, "run", &current, "m-1", START).unwrap());
    let gone = busy(apply(&mut conn, "run", &release("owner"), "m-1", START).unwrap());
    assert_eq!((gone.holder, gone.expires_at), (None, None));
}

#[test]
fn malformed_operations_are_rejected() {
    let mut conn = open_in_memory().unwrap();
    for op in [
        acquire("owner", 0),
        acquire("", 60),
        LeaseOp::Acquire {
            holder: "owner".to_owned(),
            ttl_s: 60,
            payload: Some(json!([1])),
            no_queue: false,
            lost: None,
        },
    ] {
        let result = apply(&mut conn, "x", &op, "m-1", START);
        assert!(matches!(result, Err(StoreError::Rejected(_))), "{result:?}");
    }
}

#[test]
fn each_change_and_each_new_waiter_moves_the_feed_and_names_the_lease() {
    let mut conn = open_in_memory().unwrap();
    held(apply(&mut conn, "staging", &acquire("owner", 300), "m-1", START).unwrap());
    let before = feed::current(&conn).unwrap();
    let joined = busy(apply(&mut conn, "staging", &acquire("waiter", 300), "m-2", START).unwrap());
    assert_eq!(joined.seq, Some(Seq(before.0 + 1)));
    busy(apply(&mut conn, "staging", &acquire("waiter", 300), "m-2", START).unwrap());
    assert_eq!(
        feed::current(&conn).unwrap(),
        Seq(before.0 + 1),
        "a retry is not news"
    );
    held(apply(&mut conn, "staging", &release("owner"), "m-1", START).unwrap());
    let changes = feed::since(&conn, joined.seq.unwrap(), 10).unwrap().changes;
    assert_eq!(changes.len(), 1);
    assert_eq!(
        (changes[0].kind.as_str(), changes[0].name.as_deref()),
        ("lease", Some("staging"))
    );
}

use ignite_core::ids::Seq;

fn landing(holder: &str, lost: u32) -> LeaseOp {
    LeaseOp::Acquire {
        holder: holder.to_owned(),
        ttl_s: 180,
        payload: Some(json!({"ticket": holder, "turn": lost > 1})),
        no_queue: false,
        lost: Some(lost),
    }
}

#[test]
fn a_free_lease_goes_to_the_landing_that_lost_the_most_passes_and_first_to_a_tip_round() {
    let mut conn = open_in_memory().unwrap();
    held(apply(&mut conn, "staging", &landing("owner", 2), "m-1", START).unwrap());
    let first = busy(apply(&mut conn, "staging", &landing("a", 2), "m-2", START).unwrap());
    assert_eq!(
        (first.position, first.payload["ticket"].as_str()),
        (Some(1), Some("owner"))
    );
    assert_eq!(first.payload["turn"], true);
    let second = busy(apply(&mut conn, "staging", &landing("b", 3), "m-3", START).unwrap());
    assert_eq!(second.position, Some(1), "it lost more passes");
    held(apply(&mut conn, "staging", &release("owner"), "m-1", START).unwrap());

    // The lease is free: neither a landing that lost fewer passes nor a new one takes it.
    let passed_over = busy(apply(&mut conn, "staging", &landing("a", 2), "m-2", START).unwrap());
    assert_eq!(passed_over.position, Some(2));
    assert_eq!(passed_over.payload, serde_json::Value::Null);
    // A tip round's revert, which waits in no queue, goes ahead of every landing.
    let revert = LeaseOp::Acquire {
        holder: "tip".to_owned(),
        ttl_s: 180,
        payload: Some(json!({"class": "train"})),
        no_queue: true,
        lost: None,
    };
    held(apply(&mut conn, "staging", &revert, "m-1", START).unwrap());
    held(apply(&mut conn, "staging", &release("tip"), "m-1", START).unwrap());

    // The head gives up, so the next landing does not wait for it to drop out.
    busy(apply(&mut conn, "staging", &release("b"), "m-3", START).unwrap());
    held(apply(&mut conn, "staging", &landing("a", 2), "m-2", START).unwrap());
}

/// Trains wait for an adaptation, so its landing goes before one that has lost more passes, but
/// not before the train's own writer. A closed one has no such place.
#[test]
fn the_landing_of_an_open_train_adaptation_goes_ahead_of_other_landings() {
    for open in [true, false] {
        let mut conn = open_in_memory().unwrap();
        let fields = TicketFields {
            title: Some("Adapt the repair".to_owned()),
            labels: Some(vec!["train-adaptation".to_owned()]),
            status: (!open).then_some(Status::Closed),
            ..TicketFields::default()
        };
        let request = BatchRequest {
            preconditions: vec![],
            ops: vec![Edit::Create {
                fields,
                parent: None,
                deps: vec![],
                request_key: None,
            }],
        };
        let BatchOutcome::Applied(reply) =
            batch::apply(&mut conn, &request, "test", "m-1", START).unwrap()
        else {
            panic!("the ticket was not filed");
        };
        let adaptation = reply.results[0].id.as_str().to_owned();

        held(apply(&mut conn, "staging", &landing("owner", 0), "m-1", START).unwrap());
        busy(apply(&mut conn, "staging", &landing("a", 5), "m-2", START).unwrap());
        let place =
            busy(apply(&mut conn, "staging", &landing(&adaptation, 2), "m-3", START).unwrap());
        assert_eq!(place.position, Some(if open { 1 } else { 2 }));
        let mut writer = landing("writer", 0);
        if let LeaseOp::Acquire { payload, .. } = &mut writer {
            *payload = Some(json!({"class": "train"}));
        }
        let place = busy(apply(&mut conn, "staging", &writer, "m-4", START).unwrap());
        assert_eq!(place.position, Some(1));
    }
}

#[test]
fn each_landings_hold_is_kept_with_the_passes_it_had_lost() {
    let mut conn = open_in_memory().unwrap();
    let at = |seconds: f64| START.plus_seconds(seconds);
    held(apply(&mut conn, "staging", &landing("a", 2), "m-1", START).unwrap());
    let renew = LeaseOp::Renew {
        holder: "a".to_owned(),
        ttl_s: 180,
        payload: None,
        if_revision: None,
    };
    held(apply(&mut conn, "staging", &renew, "m-1", at(60.0)).unwrap());
    busy(apply(&mut conn, "staging", &landing("b", 0), "m-2", at(200.0)).unwrap());
    held(apply(&mut conn, "staging", &release("a"), "m-1", at(200.0)).unwrap());
    // `b` dies with the lease, so its hold ends when the lease expires.
    held(apply(&mut conn, "staging", &landing("b", 0), "m-2", at(210.0)).unwrap());
    held(apply(&mut conn, "staging", &landing("c", 1), "m-1", at(1000.0)).unwrap());
    // A holder that is no landing leaves no row.
    held(apply(&mut conn, "tip-x", &acquire("tip", 60), "m-1", START).unwrap());
    held(apply(&mut conn, "tip-x", &release("tip"), "m-1", at(1.0)).unwrap());

    let holds: Vec<(String, String, String, i64, bool)> = conn
        .prepare("SELECT ticket, since, until, lost, turn FROM lease_holds ORDER BY id")
        .unwrap()
        .query_map([], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    let row = |ticket: &str, since: f64, until: f64, lost, turn| {
        (
            ticket.to_owned(),
            at(since).to_string(),
            at(until).to_string(),
            lost,
            turn,
        )
    };
    assert_eq!(
        holds,
        [
            row("a", 0.0, 200.0, 2, true),
            row("b", 210.0, 390.0, 0, false)
        ]
    );
}

/// A cloud session may run an Ignite older than the limit it should keep to, and would renew the
/// lease of its turn for as long as its checks run.
#[test]
fn a_turn_ends_five_minutes_after_it_began_however_often_it_is_renewed() {
    let mut conn = open_in_memory().unwrap();
    let at = |seconds: f64| START.plus_seconds(seconds);
    let renew = LeaseOp::Renew {
        holder: "turn".to_owned(),
        ttl_s: 180,
        payload: None,
        if_revision: None,
    };
    held(apply(&mut conn, "staging", &landing("turn", 2), "m-1", START).unwrap());
    for (asked, ends) in [
        (60.0, 240.0),
        (120.0, 300.0),
        (180.0, 300.0),
        (299.0, 300.0),
    ] {
        let lease = held(apply(&mut conn, "staging", &renew, "m-1", at(asked)).unwrap());
        assert_eq!(lease.expires_at, at(ends), "renewed after {asked} s");
    }
    busy(apply(&mut conn, "staging", &landing("next", 0), "m-2", at(299.0)).unwrap());
    busy(apply(&mut conn, "staging", &renew, "m-1", at(300.0)).unwrap());
    held(apply(&mut conn, "staging", &landing("next", 0), "m-2", at(301.0)).unwrap());
    let until: String = conn
        .query_row("SELECT until FROM lease_holds", [], |r| r.get(0))
        .unwrap();
    assert_eq!(until, at(300.0).to_string());
}

/// A lease held for a push alone, or by a tip round or a train, is kept while it is renewed.
#[test]
fn a_lease_that_is_no_turn_has_no_such_limit() {
    let mut conn = open_in_memory().unwrap();
    for op in [landing("push", 0), acquire("train", 180)] {
        let holder = match &op {
            LeaseOp::Acquire { holder, .. } => holder.clone(),
            _ => unreachable!(),
        };
        let renew = LeaseOp::Renew {
            holder: holder.clone(),
            ttl_s: 180,
            payload: None,
            if_revision: None,
        };
        held(apply(&mut conn, &holder, &op, "m-1", START).unwrap());
        for minute in 1..=10 {
            let now = START.plus_seconds(f64::from(minute) * 60.0);
            held(apply(&mut conn, &holder, &renew, "m-1", now).unwrap());
        }
    }
}

#[test]
fn a_landing_that_only_pushes_goes_ahead_of_those_that_want_a_turn() {
    let mut conn = open_in_memory().unwrap();
    held(apply(&mut conn, "staging", &landing("owner", 2), "m-1", START).unwrap());
    // `landing` wants a turn once it has lost two passes.
    let mut place = |holder: &str, lost| {
        let op = landing(holder, lost);
        busy(apply(&mut conn, "staging", &op, "m-2", START).unwrap()).position
    };
    assert_eq!(place("turn", 5), Some(1));
    assert_eq!(place("push", 0), Some(1));
    assert_eq!(place("push-lost", 1), Some(1));
    assert_eq!(place("push-late", 0), Some(3));
    assert_eq!(place("turn", 5), Some(4));

    held(apply(&mut conn, "staging", &release("owner"), "m-1", START).unwrap());
    busy(apply(&mut conn, "staging", &landing("turn", 5), "m-2", START).unwrap());
    held(apply(&mut conn, "staging", &landing("push-lost", 1), "m-2", START).unwrap());
}

/// The push found the tip moved, so the landing asks to keep the lease and recheck in it.
#[test]
fn a_push_keeps_the_lease_as_its_turn_only_when_no_waiter_lost_more_passes() {
    for (waiter_lost, kept) in [(2, true), (3, false)] {
        let mut conn = open_in_memory().unwrap();
        let mut push = landing("push", 2);
        if let LeaseOp::Acquire { payload, .. } = &mut push {
            *payload = Some(json!({"ticket": "push", "turn": false}));
        }
        held(apply(&mut conn, "staging", &push, "m-1", START).unwrap());
        let waiter = landing("waiter", waiter_lost);
        busy(apply(&mut conn, "staging", &waiter, "m-2", START).unwrap());

        let asked = apply(&mut conn, "staging", &landing("push", 2), "m-1", START).unwrap();
        assert_eq!(matches!(asked, LeaseReply::Held(_)), kept);
        let next = apply(&mut conn, "staging", &waiter, "m-2", START).unwrap();
        assert_eq!(matches!(next, LeaseReply::Held(_)), !kept);
    }
}

/// [`landing`] with an estimate of its recheck.
fn expecting(holder: &str, lost: u32, recheck_s: f64) -> LeaseOp {
    let mut op = landing(holder, lost);
    if let LeaseOp::Acquire { payload, .. } = &mut op {
        *payload = Some(json!({"ticket": holder, "turn": lost > 1, "recheck_s": recheck_s}));
    }
    op
}

/// A lease held by `owner`'s turn, and where each asker lands in its queue.
fn queue_behind_a_turn() -> (
    Connection,
    impl Fn(&mut Connection, &LeaseOp) -> Option<u32>,
) {
    let mut conn = open_in_memory().unwrap();
    held(apply(&mut conn, "staging", &landing("owner", 2), "m-1", START).unwrap());
    let place = |conn: &mut Connection, op: &LeaseOp| {
        busy(apply(conn, "staging", op, "m-2", START).unwrap()).position
    };
    (conn, place)
}

#[test]
fn a_short_turn_goes_ahead_of_longer_ones_and_behind_pushes() {
    let (mut conn, place) = queue_behind_a_turn();
    assert_eq!(place(&mut conn, &landing("unknown", 9)), Some(1));
    assert_eq!(place(&mut conn, &expecting("long", 8, 31.0)), Some(2));
    assert_eq!(place(&mut conn, &expecting("short", 2, 30.0)), Some(1));
    assert_eq!(place(&mut conn, &landing("push", 0)), Some(1));
    assert_eq!(place(&mut conn, &expecting("short", 2, 30.0)), Some(2));
    assert_eq!(place(&mut conn, &landing("unknown", 9)), Some(3));
}

/// A commit that lands while the landing waits can add checks to its recheck.
#[test]
fn a_waiter_whose_estimate_grows_loses_its_place_even_at_the_head() {
    let (mut conn, place) = queue_behind_a_turn();
    assert_eq!(place(&mut conn, &landing("other", 5)), Some(1));
    assert_eq!(place(&mut conn, &expecting("grows", 2, 12.0)), Some(1));
    held(apply(&mut conn, "staging", &release("owner"), "m-1", START).unwrap());

    assert_eq!(place(&mut conn, &expecting("grows", 2, 200.0)), Some(2));
    held(apply(&mut conn, "staging", &landing("other", 5), "m-2", START).unwrap());
}

#[test]
fn a_landing_that_short_turns_passed_three_times_goes_ahead_of_the_next() {
    let (mut conn, place) = queue_behind_a_turn();
    assert_eq!(place(&mut conn, &landing("long", 2)), Some(1));
    let mut holder = "owner".to_owned();
    let mut machine = "m-1";
    for turn in 1..=3 {
        let short = format!("short-{turn}");
        assert_eq!(place(&mut conn, &expecting(&short, 2, 5.0)), Some(1));
        held(apply(&mut conn, "staging", &release(&holder), machine, START).unwrap());
        held(
            apply(
                &mut conn,
                "staging",
                &expecting(&short, 2, 5.0),
                "m-2",
                START,
            )
            .unwrap(),
        );
        (holder, machine) = (short, "m-2");
        // It asks again while it waits, which keeps what has passed it.
        assert_eq!(place(&mut conn, &landing("long", 2)), Some(1));
    }
    assert_eq!(place(&mut conn, &expecting("short-4", 9, 5.0)), Some(2));
    held(apply(&mut conn, "staging", &release(&holder), machine, START).unwrap());
    busy(
        apply(
            &mut conn,
            "staging",
            &expecting("short-4", 9, 5.0),
            "m-2",
            START,
        )
        .unwrap(),
    );
    held(apply(&mut conn, "staging", &landing("long", 2), "m-2", START).unwrap());
}

/// The push found the tip moved. It went ahead of the waiter, so it may keep the lease only for a
/// turn that the waiter does not go ahead of.
#[test]
fn a_push_keeps_the_lease_for_no_turn_that_a_short_one_goes_ahead_of() {
    for (own, waiter, kept) in [
        (
            expecting("push", 2, 100.0),
            expecting("waiter", 2, 10.0),
            false,
        ),
        (expecting("push", 2, 10.0), landing("waiter", 7), true),
    ] {
        let mut conn = open_in_memory().unwrap();
        let mut push = landing("push", 2);
        if let LeaseOp::Acquire { payload, .. } = &mut push {
            *payload = Some(json!({"ticket": "push", "turn": false}));
        }
        held(apply(&mut conn, "staging", &push, "m-1", START).unwrap());
        busy(apply(&mut conn, "staging", &waiter, "m-2", START).unwrap());

        let asked = apply(&mut conn, "staging", &own, "m-1", START).unwrap();
        assert_eq!(matches!(asked, LeaseReply::Held(_)), kept);
    }
}
