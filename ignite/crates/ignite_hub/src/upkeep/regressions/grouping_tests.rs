//! Which ticket a failing check goes on when workers hold the open ones.

use std::collections::BTreeSet;

use rusqlite::{Connection, params};

use ignite_core::fakes::FakeClock;
use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::protocol::hub::{FoundBy, RegressionReport};
use ignite_core::protocol::tickets::{Operation, Status, TicketType};
use ignite_core::tipround::CulpritSearch;
use ignite_core::traits::Clock;
use ignite_store::hub::batch::automatic::OVERFLOW_KEY;
use ignite_store::hub::{self, tips};

use super::{OPEN_TICKETS, Outcome, file, move_check};
use crate::upkeep::filing::UPKEEP;
use crate::upkeep::tests::{all_tickets, apply, create, start, ticket};

/// A failure tip verification filed at `tip` before any culprit search, as on 2026-12-23.
fn unsearched(check: &str, tip: &str) -> RegressionReport {
    RegressionReport {
        check: CheckName::new(check).unwrap(),
        first_bad: Commit::new(tip).unwrap(),
        last_good: Commit::new("0000").unwrap(),
        caused_by: None,
        output: "assertion failed".to_owned(),
        suspects: Vec::new(),
        platform: None,
        search: Some(CulpritSearch::NotRun {
            why: "tip verification filed this failure first".to_owned(),
        }),
        found_by: FoundBy::TipVerification,
        detected_at: None,
    }
}

/// A failure whose culprit search ended at `first_bad`.
fn searched(check: &str, first_bad: &str) -> RegressionReport {
    RegressionReport {
        search: Some(CulpritSearch::Bisected { runs: 2 }),
        ..unsearched(check, first_bad)
    }
}

struct World {
    conn: Connection,
    clock: FakeClock,
}

impl World {
    fn new() -> Self {
        World {
            conn: hub::open_in_memory().unwrap(),
            clock: start(),
        }
    }

    /// Three open tickets, one per family, each held by a worker.
    fn three_held() -> (Self, [String; OPEN_TICKETS]) {
        let mut world = World::new();
        let ids = [("pytest", "1111"), ("lint", "2222"), ("docs", "3333")].map(|(family, bad)| {
            let (id, outcome) = world.file(&searched(&format!("{family}:first"), bad));
            assert_eq!(outcome, Outcome::Created);
            world.hold(&id);
            id
        });
        (world, ids)
    }

    fn file(&mut self, report: &RegressionReport) -> (String, Outcome) {
        self.clock.advance(60.0);
        file(&mut self.conn, UPKEEP, report, self.clock.now()).unwrap()
    }

    fn hold(&self, id: &str) {
        self.conn
            .execute(
                "UPDATE tickets SET status = 'in_progress', assignee = 'local_w',
                    session = 'local_w', machine = 'm-1' WHERE id = ?1",
                [id],
            )
            .unwrap();
    }

    /// The holder's machine reports `ignite land` running for the ticket.
    fn land(&self, id: &str) {
        self.conn
            .execute(
                "INSERT INTO ticket_operations (machine, ticket, verb, started)
                 VALUES ('m-1', ?1, 'land', ?2)",
                params![id, self.clock.now().to_string()],
            )
            .unwrap();
    }

    fn checks_on(&self, id: &str) -> Vec<String> {
        let mut select = self
            .conn
            .prepare("SELECT check_name FROM regressions WHERE ticket = ?1 ORDER BY check_name")
            .unwrap();
        let checks = select.query_map([id], |row| row.get(0)).unwrap();
        checks.map(Result::unwrap).collect()
    }

    fn open(&self) -> usize {
        all_tickets(&self.conn, self.clock.now())
            .iter()
            .filter(|ticket| ticket.status != Status::Closed)
            .count()
    }
}

/// The 2026-12-23 failures: many families at one tip, with every ticket held by a worker.
#[test]
fn unrelated_failures_share_one_ticket_beyond_the_limit_and_each_check_has_one_owner() {
    let (mut world, held) = World::three_held();
    let mut owners = BTreeSet::new();
    let mut filed = BTreeSet::new();
    for family in ["card-scenarios", "card-text", "client-interface", "oracle"] {
        for n in 0..10 {
            let check = format!("{family}:check_{n}");
            owners.insert(world.file(&unsearched(&check, "9999")).0);
            filed.insert(check);
        }
    }
    let [overflow] = owners.iter().collect::<Vec<_>>()[..] else {
        panic!("one ticket takes them all: {owners:?}");
    };
    assert!(!held.contains(overflow));
    assert_eq!(world.open(), OPEN_TICKETS + 1);
    assert_eq!(
        ticket(&world.conn, overflow).metadata[OVERFLOW_KEY],
        serde_json::json!(true)
    );
    for id in &held {
        assert_eq!(world.checks_on(id).len(), 1);
    }
    // Every check is on the ticket the filer named, and on that one only.
    assert_eq!(
        world
            .checks_on(overflow)
            .into_iter()
            .collect::<BTreeSet<_>>(),
        filed
    );

    // It stays the only one once a worker holds it.
    world.hold(overflow);
    let (joined, outcome) = world.file(&unsearched("rust:late", "aaaa"));
    assert_eq!((&joined, outcome), (overflow, Outcome::Added));
    assert_eq!(world.open(), OPEN_TICKETS + 1);
}

#[test]
fn a_held_ticket_takes_only_its_own_family_or_its_own_suspected_commit() {
    let (mut world, [python, lint, _]) = World::three_held();
    // The same family.
    assert_eq!(world.file(&unsearched("pytest:second", "9999")).0, python);
    // Now a held ticket has a check that failed at tip 9999. The tip alone is no shared cause.
    let (other, outcome) = world.file(&unsearched("rust:one", "9999"));
    assert_eq!(outcome, Outcome::Created);
    // A search that ended at the held ticket's commit is.
    assert_eq!(world.file(&searched("rust:two", "2222")).0, lint);
    assert_eq!(world.checks_on(&other), ["rust:one"]);
}

#[test]
fn a_check_with_the_same_culprit_ticket_joins_the_held_ticket() {
    let mut world = World::new();
    let culprit = apply(
        &mut world.conn,
        vec![create("Break two checks", TicketType::Task, None, &[])],
        world.clock.now(),
    )
    .remove(0);
    let mut first = searched("pytest:first", "1111");
    first.caused_by = Some(TicketId::new(&culprit).unwrap());
    let (id, _) = world.file(&first);
    world.hold(&id);
    let mut second = searched("rust:second", "1112");
    second.caused_by.clone_from(&first.caused_by);
    assert_eq!(world.file(&second), (id, Outcome::Added));
}

#[test]
fn an_unheld_ticket_takes_a_failure_that_fits_no_held_one() {
    let (mut world, [_, lint, _]) = World::three_held();
    world
        .conn
        .execute(
            "UPDATE tickets SET status = 'open', assignee = NULL WHERE id = ?1",
            [&lint],
        )
        .unwrap();
    assert_eq!(
        world.file(&unsearched("rust:one", "9999")),
        (lint, Outcome::Added)
    );
    assert_eq!(world.open(), OPEN_TICKETS);
}

#[test]
fn a_ticket_that_is_landing_takes_no_check() {
    let (mut world, [python, ..]) = World::three_held();
    world.land(&python);
    // Neither its family, nor its suspected commit, nor a worker's move adds one.
    let (overflow, outcome) = world.file(&unsearched("pytest:second", "9999"));
    assert_eq!(outcome, Outcome::Created);
    assert_eq!(world.file(&searched("rust:one", "1111")).0, overflow);
    let now = world.clock.now();
    let check = CheckName::new("rust:one").unwrap();
    let refused = move_check(&mut world.conn, UPKEEP, &check, &python, now).unwrap_err();
    assert!(refused.to_string().contains("is landing"), "{refused}");
    assert_eq!(world.checks_on(&python), ["pytest:first"]);

    // The ticket beyond the limit lands too, so the next failure files its successor, once.
    world.hold(&overflow);
    world.land(&overflow);
    let (next, outcome) = world.file(&unsearched("rust:two", "aaaa"));
    assert_eq!(outcome, Outcome::Created);
    assert_eq!(world.file(&unsearched("oracle:one", "bbbb")).0, next);
    assert_eq!(world.checks_on(&overflow), ["pytest:second", "rust:one"]);
}

/// A cloud session's landing is known from its progress reports, not from a heartbeat.
#[test]
fn a_cloud_landing_takes_no_check_until_its_reports_stop() {
    let mut world = World::new();
    let (id, _) = world.file(&searched("rust:one", "1111"));
    world.hold(&id);
    world
        .conn
        .execute(
            "INSERT INTO cloud_tokens (hash, scope, ticket, created_at, expires_at,
                                       progress_at, progress_verb)
             VALUES ('h', 'work', ?1, ?2, ?2, ?2, 'land')",
            params![id, world.clock.now().to_string()],
        )
        .unwrap();
    assert_ne!(world.file(&searched("rust:two", "1111")).0, id);
    world.clock.advance(3_600.0);
    assert_eq!(
        world.file(&searched("lint:three", "1111")).1,
        Outcome::Added
    );
}

#[test]
fn a_fixed_check_that_fails_again_leaves_the_ticket_that_is_landing() {
    let mut world = World::new();
    let (id, _) = world.file(&searched("rust:one", "1111"));
    world.file(&searched("rust:two", "1111"));
    tips::regression_fixed(&world.conn, "rust:one").unwrap();
    world.hold(&id);
    world.land(&id);
    let (other, outcome) = world.file(&searched("rust:one", "1111"));
    assert_eq!(outcome, Outcome::Created);
    assert_ne!(other, id);
    assert_eq!(world.checks_on(&other), ["rust:one"]);
    assert_eq!(world.checks_on(&id), ["rust:two"]);
}

#[test]
fn a_reopened_ticket_can_be_the_one_beyond_the_limit() {
    let mut world = World::new();
    let (old, _) = world.file(&searched("rust:one", "0001"));
    let close = Operation::Close {
        id: old.clone(),
        reason: "fixed".to_owned(),
        include_ready: false,
    };
    apply(&mut world.conn, vec![close], world.clock.now());
    for (family, bad) in [("pytest", "1111"), ("lint", "2222"), ("docs", "3333")] {
        let (id, _) = world.file(&searched(&format!("{family}:first"), bad));
        world.hold(&id);
    }
    assert_eq!(
        world.file(&unsearched("rust:one", "9999")),
        (old.clone(), Outcome::Reopened)
    );
    assert_eq!(world.file(&unsearched("oracle:one", "aaaa")).0, old);
    assert_eq!(world.open(), OPEN_TICKETS + 1);
}
