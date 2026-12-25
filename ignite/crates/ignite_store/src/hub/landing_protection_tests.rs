//! Which landing the hub protects from rebase conflicts, from when and for how long.

use ignite_core::protocol::tickets::{BatchRequest, Operation as Edit, TicketFields};

use super::*;
use crate::hub::batch::{self, BatchOutcome};
use crate::hub::open_in_memory;

const START: Timestamp = Timestamp::from_millis(1_800_000_000_000);

fn at(minutes: f64) -> Timestamp {
    START.plus_seconds(minutes * 60.0)
}

fn ask(conn: &mut Connection, ticket: &str, step: ProtectionStep, now: Timestamp) -> u32 {
    let ticket = ticket.parse().unwrap();
    answer(conn, &ProtectionRequest { ticket, step }, now)
        .unwrap()
        .lost
}

fn lose(conn: &mut Connection, ticket: &str, now: Timestamp) -> u32 {
    ask(conn, ticket, ProtectionStep::Lost, now)
}

/// The landing of `ticket` that began at `landing` asks for protection, or renews it.
fn protect(conn: &mut Connection, ticket: &str, landing: Timestamp, now: Timestamp) {
    let commit = "a".repeat(40).parse().unwrap();
    let step = ProtectionStep::Protect { landing, commit };
    ask(conn, ticket, step, now);
}

/// The ticket whose landing that of `ticket` must not conflict with.
fn seen_by(conn: &mut Connection, ticket: &str, now: Timestamp) -> Option<String> {
    let ticket = ticket.parse().unwrap();
    let step = ProtectionStep::Look;
    let reply = answer(conn, &ProtectionRequest { ticket, step }, now).unwrap();
    reply.protected.map(|landing| landing.ticket.to_string())
}

/// Files a ticket and returns its ID.
fn create(conn: &mut Connection, label: &str) -> String {
    let request = BatchRequest {
        preconditions: vec![],
        ops: vec![Edit::Create {
            fields: TicketFields {
                title: Some("Work".to_owned()),
                labels: Some(vec![label.to_owned()]),
                ..TicketFields::default()
            },
            parent: None,
            deps: vec![],
            request_key: None,
        }],
    };
    let BatchOutcome::Applied(reply) = batch::apply(conn, &request, "test", "m-1", START).unwrap()
    else {
        panic!("the ticket was not filed");
    };
    reply.results[0].id.as_str().to_owned()
}

#[test]
fn a_ticket_is_protected_after_two_conflicts_and_only_from_others() {
    let mut conn = open_in_memory().unwrap();
    assert_eq!(lose(&mut conn, "TA", at(0.0)), 1);
    protect(&mut conn, "TA", at(1.0), at(1.0));
    assert_eq!(seen_by(&mut conn, "TB", at(1.0)), None);

    assert_eq!(lose(&mut conn, "TA", at(2.0)), 2);
    protect(&mut conn, "TA", at(3.0), at(3.0));
    assert_eq!(seen_by(&mut conn, "TB", at(3.0)).as_deref(), Some("TA"));
    assert_eq!(seen_by(&mut conn, "TA", at(3.0)), None);

    let landing = at(3.0);
    ask(&mut conn, "TA", ProtectionStep::End { landing }, at(4.0));
    assert_eq!(seen_by(&mut conn, "TB", at(4.0)), None);
}

#[test]
fn conflicts_are_forgotten_six_hours_after_the_last_one_and_when_the_ticket_lands_or_closes() {
    let mut conn = open_in_memory().unwrap();
    lose(&mut conn, "TA", at(0.0));
    assert_eq!(lose(&mut conn, "TA", at(300.0)), 2);
    let count = |conn: &mut Connection, now| ask(conn, "TA", ProtectionStep::Count, now);
    assert_eq!(count(&mut conn, at(659.0)), 2);
    assert_eq!(count(&mut conn, at(660.0)), 0);
    assert_eq!(lose(&mut conn, "TA", at(661.0)), 1);
    forget(&conn, "TA").unwrap();
    assert_eq!(count(&mut conn, at(661.0)), 0);

    let ticket = create(&mut conn, "feature");
    assert_eq!(lose(&mut conn, &ticket, at(662.0)), 1);
    let close = "UPDATE tickets SET status = 'closed' WHERE id = ?1";
    conn.execute(close, [&ticket]).unwrap();
    let left = ask(&mut conn, &ticket, ProtectionStep::Count, at(662.0));
    assert_eq!(left, 0);
}

/// Every ticket whose landing that of `ticket` must not conflict with.
fn all_seen_by(conn: &mut Connection, ticket: &str, now: Timestamp) -> Vec<String> {
    let ticket = ticket.parse().unwrap();
    let step = ProtectionStep::Look;
    let reply = answer(conn, &ProtectionRequest { ticket, step }, now).unwrap();
    assert_eq!(reply.protected.as_ref(), reply.all.first());
    let names = reply.all.iter().map(|landing| landing.ticket.to_string());
    names.collect()
}

#[test]
fn four_landings_at_a_time_are_protected_the_oldest_first_and_for_30_minutes() {
    let mut conn = open_in_memory().unwrap();
    // They ask in this order, a minute apart, and each renews its request every minute.
    let asked = ["TE", "TD", "TC", "TB", "TA"];
    for ticket in asked {
        lose(&mut conn, ticket, at(0.0));
        lose(&mut conn, ticket, at(0.0));
    }
    for minute in 0..34 {
        let now = at(f64::from(minute));
        for (began, ticket) in (0..).zip(asked) {
            if began <= minute {
                protect(&mut conn, ticket, at(f64::from(began)), now);
            }
        }
        let expected = match minute {
            0..5 => &asked[..=usize::try_from(minute).unwrap().min(3)],
            5..30 => &asked[..4],
            // The first one's time is over and renewing gets it no second turn, so the fifth
            // begins. The others end a minute apart.
            _ => &asked[usize::try_from(minute).unwrap() - 29..],
        };
        assert_eq!(all_seen_by(&mut conn, "TZ", now), expected, "{minute}");
    }
}

/// The landing of `ticket` that began at minute `from` renews its request every minute, up to and
/// with minute `to`.
fn renews(conn: &mut Connection, ticket: &str, from: u32, to: u32) {
    for minute in from..=to {
        protect(conn, ticket, at(f64::from(from)), at(f64::from(minute)));
    }
}

#[test]
fn a_landing_that_begins_again_has_only_the_time_its_ticket_has_left() {
    let mut conn = open_in_memory().unwrap();
    lose(&mut conn, "TA", at(0.0));
    lose(&mut conn, "TA", at(0.0));
    // The first landing fails after 15 minutes, and the second one's machine is gone after 5.
    renews(&mut conn, "TA", 0, 15);
    let landing = at(0.0);
    ask(&mut conn, "TA", ProtectionStep::End { landing }, at(15.0));
    renews(&mut conn, "TA", 20, 25);
    assert_eq!(seen_by(&mut conn, "TZ", at(27.0)).as_deref(), Some("TA"));
    assert_eq!(seen_by(&mut conn, "TZ", at(30.0)), None);
    // The hub believed in it for 8 minutes, so the third has 7. It replaces no other one.
    renews(&mut conn, "TA", 40, 46);
    assert_eq!(seen_by(&mut conn, "TZ", at(46.0)).as_deref(), Some("TA"));
    renews(&mut conn, "TA", 40, 47);
    assert_eq!(seen_by(&mut conn, "TZ", at(47.0)), None);
    // A landing that replaces it without a word of its end gets none either.
    renews(&mut conn, "TA", 48, 49);
    assert_eq!(seen_by(&mut conn, "TZ", at(49.0)), None);

    // One more conflict does not start the time again, and the second one does.
    lose(&mut conn, "TA", at(50.0));
    renews(&mut conn, "TA", 51, 52);
    assert_eq!(seen_by(&mut conn, "TZ", at(52.0)), None);
    let landing = at(51.0);
    ask(&mut conn, "TA", ProtectionStep::End { landing }, at(53.0));
    lose(&mut conn, "TA", at(53.0));
    renews(&mut conn, "TA", 54, 83);
    assert_eq!(seen_by(&mut conn, "TZ", at(83.0)).as_deref(), Some("TA"));
    assert_eq!(seen_by(&mut conn, "TZ", at(84.0)), None);
}

#[test]
fn a_ticket_without_time_left_takes_no_place_from_another() {
    let mut conn = open_in_memory().unwrap();
    for ticket in ["TA", "TB", "TC", "TD", "TE"] {
        lose(&mut conn, ticket, at(0.0));
        lose(&mut conn, ticket, at(0.0));
    }
    renews(&mut conn, "TA", 0, 30);
    for (minute, ticket) in [(31, "TA"), (32, "TB"), (32, "TC"), (32, "TD"), (32, "TE")] {
        renews(&mut conn, ticket, minute, 32);
    }
    let protected = all_seen_by(&mut conn, "TZ", at(32.0));
    assert_eq!(protected, ["TB", "TC", "TD", "TE"]);
}

#[test]
fn protected_landings_wait_only_for_those_that_asked_earlier() {
    let mut conn = open_in_memory().unwrap();
    for (minute, ticket) in [(0.0, "TC"), (1.0, "TA"), (2.0, "TB")] {
        lose(&mut conn, ticket, at(minute));
        lose(&mut conn, ticket, at(minute));
        protect(&mut conn, ticket, at(minute), at(minute));
    }
    assert_eq!(all_seen_by(&mut conn, "TC", at(2.0)), [""; 0]);
    assert_eq!(all_seen_by(&mut conn, "TA", at(2.0)), ["TC"]);
    assert_eq!(all_seen_by(&mut conn, "TB", at(2.0)), ["TC", "TA"]);
}

#[test]
fn a_landing_whose_machine_is_gone_is_not_protected() {
    let mut conn = open_in_memory().unwrap();
    lose(&mut conn, "TA", at(0.0));
    lose(&mut conn, "TA", at(0.0));
    protect(&mut conn, "TA", at(0.0), at(0.0));
    assert_eq!(seen_by(&mut conn, "TB", at(2.9)).as_deref(), Some("TA"));
    assert_eq!(seen_by(&mut conn, "TB", at(3.0)), None);
}

#[test]
fn repairs_and_landings_during_an_emergency_never_wait() {
    let mut conn = open_in_memory().unwrap();
    let repairs = ["train-repair", "train-adaptation", "regression"];
    let repairs = repairs.map(|label| create(&mut conn, label));
    let plain = create(&mut conn, "feature");
    lose(&mut conn, "TA", at(0.0));
    lose(&mut conn, "TA", at(0.0));
    protect(&mut conn, "TA", at(0.0), at(0.0));
    for repair in &repairs {
        assert_eq!(seen_by(&mut conn, repair, at(1.0)), None, "{repair}");
    }
    assert_eq!(seen_by(&mut conn, &plain, at(1.0)).as_deref(), Some("TA"));

    let emergency = serde_json::from_value(serde_json::json!({
        "ticket": "TINCIDENT", "session": "s", "machine": "m-1", "scope": "landings",
        "declared_at": at(1.0), "renewed_at": at(1.0),
    }))
    .unwrap();
    emergency::impose(&conn, &emergency).unwrap();
    assert_eq!(seen_by(&mut conn, &plain, at(1.0)), None);
}
