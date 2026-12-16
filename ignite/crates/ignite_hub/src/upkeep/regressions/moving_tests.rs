use std::collections::BTreeMap;

use rusqlite::Connection;

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit, InputHash, MachineId, RecordId};
use ignite_core::protocol::Outcome as ResultOutcome;
use ignite_core::protocol::hub::{
    FoundBy, NewResult, RegressionReport, ResultCost, ResultKey, TipState, TipVerified,
};
use ignite_core::protocol::tickets::{EdgeKind, Operation, Status, TicketFields, TicketType};
use ignite_core::time::Timestamp;
use ignite_core::traits::Clock;
use ignite_store::StoreError;
use ignite_store::hub::{self, edges, results, tickets, tips};

use super::super::reopen_tests::publish_families;
use super::super::{ADDED_KEY, Outcome, file, mark_fixed, settle};
use super::{Moved, move_check};
use crate::upkeep::filing::{Author, UPKEEP};
use crate::upkeep::freeze_holds::{HOLD_TICKET, TICKET_HOLD_LASTS_S};
use crate::upkeep::tests::{apply, create, start, ticket};

const WORKER: Author = Author {
    actor: "local_w",
    machine: "m-1",
};

fn failing(check: &str, first_bad: &str) -> RegressionReport {
    RegressionReport {
        check: CheckName::new(check).unwrap(),
        first_bad: Commit::new(first_bad).unwrap(),
        last_good: Commit::new("0000").unwrap(),
        caused_by: None,
        output: "assertion failed".to_owned(),
        suspects: Vec::new(),
        platform: None,
        search: None,
        found_by: FoundBy::TipVerification,
        detected_at: None,
    }
}

fn close(conn: &mut Connection, id: &str, now: Timestamp) {
    let op = Operation::Close {
        id: id.to_owned(),
        reason: "fixed".to_owned(),
        include_ready: false,
    };
    apply(conn, vec![op], now);
}

fn name(check: &str) -> CheckName {
    CheckName::new(check).unwrap()
}

/// Regression ticket ANSGS held `master` back for hours: the hub had grouped a second check
/// onto it, a worker split that check out into a ticket of its own, but the hub still mapped the
/// check to ANSGS, so every later failure of it reopened ANSGS.
#[test]
fn a_moved_check_fails_again_and_reopens_its_new_ticket_not_the_source() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let (source, _) = file(
        &mut conn,
        UPKEEP,
        &failing("rust:a::one", "1111"),
        clock.now(),
    )
    .unwrap();
    clock.advance(60.0);
    let (grouped, outcome) = file(
        &mut conn,
        UPKEEP,
        &failing("counts:rollouts", "1111"),
        clock.now(),
    )
    .unwrap();
    assert_eq!(
        (grouped.as_str(), outcome),
        (source.as_str(), Outcome::Added)
    );

    clock.advance(60.0);
    let split = apply(
        &mut conn,
        vec![create("Fix rollouts", TicketType::Bug, None, &[])],
        clock.now(),
    )
    .remove(0);
    clock.advance(60.0);
    let moved = move_check(
        &mut conn,
        WORKER,
        &name("counts:rollouts"),
        &split,
        clock.now(),
    )
    .unwrap();
    assert_eq!(moved.from.as_str(), source);
    assert_eq!(moved.to.as_str(), split);
    let target = ticket(&conn, &split);
    assert!(target.labels.contains(&"regression".to_owned()));
    assert!(target.labels.contains(&"check:counts".to_owned()));
    assert_eq!(
        target.metadata[ADDED_KEY],
        serde_json::json!(clock.now().to_string())
    );
    let told = tickets::comments(&conn, &source).unwrap();
    assert!(
        told.last()
            .unwrap()
            .text
            .contains("its other checks pass: rust:a::one")
    );

    // Moving it again to where it already is changes nothing.
    let comments = tickets::comments(&conn, &split).unwrap().len();
    let again = move_check(
        &mut conn,
        WORKER,
        &name("counts:rollouts"),
        &split,
        clock.now(),
    );
    let already = Moved {
        from: moved.to.clone(),
        to: moved.to,
    };
    assert_eq!(again.unwrap(), already);
    assert_eq!(tickets::comments(&conn, &split).unwrap().len(), comments);

    // The source's fix lands, but the moved check still fails: the source stays closed.
    clock.advance(60.0);
    close(&mut conn, &source, clock.now());
    clock.advance(60.0);
    let (filed, outcome) = file(
        &mut conn,
        UPKEEP,
        &failing("counts:rollouts", "3333"),
        clock.now(),
    )
    .unwrap();
    assert_eq!(
        (filed.as_str(), outcome),
        (split.as_str(), Outcome::Unchanged)
    );
    assert_eq!(ticket(&conn, &source).status, Status::Closed);

    // After the new ticket closes, a later failure reopens it and not the source.
    clock.advance(60.0);
    close(&mut conn, &split, clock.now());
    clock.advance(60.0);
    let (filed, outcome) = file(
        &mut conn,
        UPKEEP,
        &failing("counts:rollouts", "4444"),
        clock.now(),
    )
    .unwrap();
    assert_eq!(
        (filed.as_str(), outcome),
        (split.as_str(), Outcome::Reopened)
    );
    assert_eq!(ticket(&conn, &split).status, Status::Open);
    assert_eq!(ticket(&conn, &source).status, Status::Closed);
}

#[test]
fn a_grouped_check_reopening_a_regression_updates_the_title_and_body() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let mut initial = failing("rust:a::one", "1111");
    initial.platform = Some(Os::Macos);
    let (id, _) = file(&mut conn, UPKEEP, &initial, clock.now()).unwrap();
    assert_eq!(ticket(&conn, &id).needs_os, Some(Os::Macos));
    let mut grouped = failing("source:file-length", "1111");
    let (same, outcome) = file(&mut conn, UPKEEP, &grouped, clock.now()).unwrap();
    assert_eq!((same.as_str(), outcome), (id.as_str(), Outcome::Added));
    clock.advance(600.0);
    close(&mut conn, &id, clock.now());
    tips::regression_fixed(&conn, "rust:a::one").unwrap();
    clock.advance(600.0);
    grouped.first_bad = Commit::new("2222").unwrap();
    grouped.output = "file.rs: 801 lines".to_owned();
    let (reopened_id, outcome) = file(&mut conn, UPKEEP, &grouped, clock.now()).unwrap();
    assert_eq!(
        (reopened_id.as_str(), outcome),
        (id.as_str(), Outcome::Reopened)
    );
    let reopened = ticket(&conn, &id);
    assert_eq!(reopened.title, "Regression: source:file-length");
    assert_eq!(reopened.needs_os, None);
    assert!(
        reopened
            .body
            .contains("rerun: ignite test source:file-length")
    );
    assert!(reopened.body.contains("file.rs: 801 lines"));
}

fn verified(conn: &Connection, sha: &str, passes: &[(&str, Os)], at: Timestamp) {
    tips::seen(conn, sha, at).unwrap();
    let keys = passes
        .iter()
        .map(|(check, os)| ResultKey {
            check: name(check),
            hash: InputHash::new("a".repeat(64)).unwrap(),
            platform: Some(*os),
        })
        .collect();
    tips::verified(
        conn,
        &TipVerified {
            commit: Commit::new(sha).unwrap(),
            machine: MachineId::new("m-1").unwrap(),
            state: TipState::Verified,
            regression_passes: Some(keys),
            regression_absences: None,
            regression_listed: None,
            failed_descendant: None,
            failure: None,
        },
        at,
    )
    .unwrap();
}

#[test]
fn a_grouped_check_that_reopens_on_linux_requires_a_linux_pass() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    publish_families(&conn);
    let mut mac = failing("sdk:phone", "1111");
    mac.platform = Some(Os::Macos);
    let (id, _) = file(&mut conn, UPKEEP, &mac, clock.now()).unwrap();
    let mut lint = failing("lint:desktop", "1111");
    lint.platform = Some(Os::Macos);
    assert_eq!(
        file(&mut conn, UPKEEP, &lint, clock.now()).unwrap(),
        (id.clone(), Outcome::Added)
    );
    assert_eq!(ticket(&conn, &id).needs_os, Some(Os::Macos));
    clock.advance(60.0);
    close(&mut conn, &id, clock.now());
    tips::regression_fixed(&conn, "sdk:phone").unwrap();

    clock.advance(60.0);
    lint.first_bad = Commit::new("2222").unwrap();
    lint.platform = Some(Os::Linux);
    assert_eq!(
        file(&mut conn, UPKEEP, &lint, clock.now()).unwrap(),
        (id.clone(), Outcome::Reopened)
    );
    assert_eq!(ticket(&conn, &id).needs_os, None);

    clock.advance(60.0);
    verified(&conn, "3333", &[("lint:desktop", Os::Macos)], clock.now());
    assert!(settle(&mut conn, clock.now()).unwrap().is_empty());
    assert_eq!(ticket(&conn, &id).status, Status::Open);
    clock.advance(60.0);
    verified(&conn, "4444", &[("lint:desktop", Os::Linux)], clock.now());
    assert_eq!(settle(&mut conn, clock.now()).unwrap(), [id]);
}

#[test]
fn a_mixed_group_can_go_to_either_os_but_requires_both_passes() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let mut mac = failing("test:one", "1111");
    mac.platform = Some(Os::Macos);
    let (id, _) = file(&mut conn, UPKEEP, &mac, clock.now()).unwrap();
    let mut linux = failing("lint:desktop", "1111");
    linux.platform = Some(Os::Linux);
    assert_eq!(
        file(&mut conn, UPKEEP, &linux, clock.now()).unwrap(),
        (id.clone(), Outcome::Added)
    );
    assert_eq!(ticket(&conn, &id).needs_os, None);

    clock.advance(60.0);
    verified(
        &conn,
        "2222",
        &[("test:one", Os::Macos), ("lint:desktop", Os::Macos)],
        clock.now(),
    );
    assert!(settle(&mut conn, clock.now()).unwrap().is_empty());
    clock.advance(60.0);
    verified(
        &conn,
        "3333",
        &[("test:one", Os::Macos), ("lint:desktop", Os::Linux)],
        clock.now(),
    );
    assert_eq!(settle(&mut conn, clock.now()).unwrap(), [id]);
}

#[test]
fn explicit_needs_os_is_preserved_across_reopen() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    publish_families(&conn);
    // A person explicitly sets needs_os on a portable regression ticket.
    let (id, _) = file(
        &mut conn,
        UPKEEP,
        &failing("lint:desktop", "1111"),
        clock.now(),
    )
    .unwrap();
    assert_eq!(ticket(&conn, &id).needs_os, None);
    apply(
        &mut conn,
        vec![Operation::Update {
            id: id.clone(),
            set: Some(TicketFields {
                needs_os: Some(Some(Os::Macos)),
                ..TicketFields::default()
            }),
            add_labels: Vec::new(),
            remove_labels: Vec::new(),
            set_meta: BTreeMap::new(),
            unset_meta: Vec::new(),
        }],
        clock.now(),
    );
    clock.advance(600.0);
    close(&mut conn, &id, clock.now());

    clock.advance(600.0);
    let mut linux = failing("lint:desktop", "2222");
    linux.platform = Some(Os::Linux);
    let (reopened_id, outcome) = file(&mut conn, UPKEEP, &linux, clock.now()).unwrap();
    assert_eq!(
        (reopened_id.as_str(), outcome),
        (id.as_str(), Outcome::Reopened)
    );
    assert_eq!(ticket(&conn, &id).needs_os, Some(Os::Macos));

    // A check moved to a ticket with an explicit OS keeps that requirement on reopen.
    let split = apply(
        &mut conn,
        vec![Operation::Create {
            fields: TicketFields {
                title: Some("Fix macOS host issue".to_owned()),
                ticket_type: Some(TicketType::Bug),
                needs_os: Some(Some(Os::Macos)),
                ..TicketFields::default()
            },
            parent: None,
            deps: Vec::new(),
            request_key: None,
        }],
        clock.now(),
    )
    .remove(0);
    let check = name("lint:desktop");
    move_check(&mut conn, WORKER, &check, &split, clock.now()).unwrap();
    clock.advance(600.0);
    close(&mut conn, &split, clock.now());
    clock.advance(600.0);
    linux.first_bad = Commit::new("3333").unwrap();
    let (reopened_split, outcome) = file(&mut conn, UPKEEP, &linux, clock.now()).unwrap();
    assert_eq!(
        (reopened_split.as_str(), outcome),
        (split.as_str(), Outcome::Reopened)
    );
    assert_eq!(ticket(&conn, &split).needs_os, Some(Os::Macos));
    clock.advance(60.0);
    verified(&conn, "4444", &[("lint:desktop", Os::Macos)], clock.now());
    assert!(settle(&mut conn, clock.now()).unwrap().is_empty());
    clock.advance(60.0);
    verified(&conn, "5555", &[("lint:desktop", Os::Linux)], clock.now());
    assert_eq!(settle(&mut conn, clock.now()).unwrap(), [split]);
}

#[test]
fn a_move_is_refused_without_a_regression_or_onto_a_closed_ticket() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let (source, _) = file(
        &mut conn,
        UPKEEP,
        &failing("rust:a::one", "1111"),
        clock.now(),
    )
    .unwrap();
    let other = apply(
        &mut conn,
        vec![create("Other", TicketType::Bug, None, &[])],
        clock.now(),
    )
    .remove(0);
    let refused = |result: Result<Moved, StoreError>| match result {
        Err(StoreError::Rejected(message)) => message,
        other => panic!("expected a refusal, got {other:?}"),
    };

    let unknown = move_check(
        &mut conn,
        WORKER,
        &name("rust:a::none"),
        &other,
        clock.now(),
    );
    assert!(refused(unknown).contains("has no regression ticket"));

    close(&mut conn, &other, clock.now());
    let closed = move_check(&mut conn, WORKER, &name("rust:a::one"), &other, clock.now());
    assert!(refused(closed).contains("is closed"));
    let still: String = conn
        .query_row(
            "SELECT ticket FROM regressions WHERE check_name = 'rust:a::one'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(still, source);
}

#[test]
fn a_check_keeps_its_owner_when_the_split_waits_for_that_owner_to_close() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let check = name("rust:a::one");
    let (source, _) = file(
        &mut conn,
        UPKEEP,
        &failing(check.as_str(), "1111"),
        clock.now(),
    )
    .unwrap();
    let tickets = apply(
        &mut conn,
        vec![
            create("Intermediate repair", TicketType::Task, None, &[]),
            create("Split repair", TicketType::Bug, None, &[]),
        ],
        clock.now(),
    );
    let [intermediate, split] = tickets.as_slice() else {
        panic!("expected two tickets");
    };
    edges::add(&conn, intermediate, &source, EdgeKind::Blocks).unwrap();
    edges::add(&conn, split, intermediate, EdgeKind::Blocks).unwrap();
    let source_comments = tickets::comments(&conn, &source).unwrap();

    let rejected = move_check(&mut conn, WORKER, &check, split, clock.now()).unwrap_err();

    assert!(
        rejected
            .to_string()
            .contains(&format!("{split} waits for {source}"))
    );
    assert_eq!(
        tickets::comments(&conn, &source).unwrap().len(),
        source_comments.len()
    );
    assert!(tickets::comments(&conn, split).unwrap().is_empty());
    assert!(
        !ticket(&conn, split)
            .labels
            .contains(&"regression".to_owned())
    );
    // A provenance link preserves the relationship without making the new owner wait.
    edges::add(&conn, split, intermediate, EdgeKind::DiscoveredFrom).unwrap();
    let moved = move_check(&mut conn, WORKER, &check, split, clock.now()).unwrap();
    assert_eq!(moved.from.as_str(), source);
    assert_eq!(moved.to.as_str(), split);
}

/// Regression epic EYT2J held `master` back unclaimed for hours: a worker moved a check onto the
/// epic, the hub then grouped an unrelated failure onto it, and no worker can claim an epic that
/// has open children.
#[test]
fn an_epic_neither_takes_a_moved_check_nor_a_grouped_failure() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let (source, _) = file(
        &mut conn,
        UPKEEP,
        &failing("rust:a::one", "1111"),
        clock.now(),
    )
    .unwrap();
    let epic = apply(
        &mut conn,
        vec![create("Epic", TicketType::Epic, None, &[])],
        clock.now(),
    )
    .remove(0);

    let refused = move_check(&mut conn, WORKER, &name("rust:a::one"), &epic, clock.now())
        .unwrap_err()
        .to_string();
    assert!(refused.contains("is an epic"), "{refused}");

    // An epic that already holds a check, from before moves refused epics, takes no new one,
    // even one that shares its first bad commit.
    conn.execute(
        "UPDATE regressions SET ticket = ?1 WHERE check_name = 'rust:a::one'",
        [&epic],
    )
    .unwrap();
    close(&mut conn, &source, clock.now());
    clock.advance(60.0);
    let (filed, outcome) = file(
        &mut conn,
        UPKEEP,
        &failing("rust:a::two", "1111"),
        clock.now(),
    )
    .unwrap();
    assert_ne!(filed, epic);
    assert_eq!(outcome, Outcome::Created);
}

/// Holds `id` until `blocker` closes, as `ignite release --hold-until <blocker>` does.
fn hold(conn: &mut Connection, id: &str, blocker: &str, now: Timestamp) {
    let op = Operation::Update {
        id: id.to_owned(),
        set: Some(TicketFields {
            defer_until: Some(Some(now.plus_seconds(TICKET_HOLD_LASTS_S))),
            ..TicketFields::default()
        }),
        add_labels: Vec::new(),
        remove_labels: Vec::new(),
        set_meta: BTreeMap::from([(HOLD_TICKET.to_owned(), serde_json::json!(blocker))]),
        unset_meta: Vec::new(),
    };
    apply(conn, vec![op], now);
}

/// Regression ticket ANXM8 was released with `--hold-until EA952.5.12`, because its search
/// check was the failure EA952.5.12 was fixing. Moving that check onto EA952.5.12 left ANXM8
/// held for a day although its other checks had nothing to do with EA952.5.12.
#[test]
fn moving_a_check_onto_the_ticket_a_hold_names_ends_the_hold() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let (held, _) = file(
        &mut conn,
        UPKEEP,
        &failing("rust:a::one", "1111"),
        clock.now(),
    )
    .unwrap();
    let (other, _) = file(&mut conn, UPKEEP, &failing("search:b", "1111"), clock.now()).unwrap();
    assert_eq!(held, other);
    let made = apply(
        &mut conn,
        vec![
            create("Fix search", TicketType::Bug, None, &[]),
            create("Fix something else", TicketType::Bug, None, &[]),
        ],
        clock.now(),
    );
    let (fixing, third) = (&made[0], &made[1]);

    // A hold naming a third ticket survives the move.
    clock.advance(60.0);
    hold(&mut conn, &held, third, clock.now());
    move_check(&mut conn, WORKER, &name("search:b"), fixing, clock.now()).unwrap();
    let kept = ticket(&conn, &held);
    assert!(kept.defer_until.is_some());
    assert_eq!(kept.metadata[HOLD_TICKET], serde_json::json!(third));

    // A hold naming the target ends in the same request, and the source says why.
    clock.advance(60.0);
    move_check(&mut conn, WORKER, &name("search:b"), &held, clock.now()).unwrap();
    hold(&mut conn, &held, fixing, clock.now());
    clock.advance(60.0);
    move_check(&mut conn, WORKER, &name("search:b"), fixing, clock.now()).unwrap();
    let ended = ticket(&conn, &held);
    assert_eq!(ended.status, Status::Open);
    assert_eq!(ended.defer_until, None);
    assert!(!ended.metadata.contains_key(HOLD_TICKET));
    let said = tickets::comments(&conn, &held).unwrap();
    let said = &said.last().unwrap().text;
    assert!(said.contains(&format!("moved to {fixing}")), "{said}");
    assert!(said.contains("remain on it: rust:a::one"), "{said}");
}

fn passed_on(conn: &mut Connection, check: &str, platform: Os, now: Timestamp) {
    let result = NewResult {
        key: ResultKey {
            check: name(check),
            hash: InputHash::new(platform.as_str().len().to_string().repeat(64)).unwrap(),
            platform: Some(platform),
        },
        outcome: ResultOutcome::Pass,
        machine: MachineId::new("m-1").unwrap(),
        record: RecordId(1),
        output: None,
        tail: None,
        cost: ResultCost::default(),
        areas: Vec::new(),
        stage: None,
    };
    results::store(conn, &[result], now).unwrap();
}

fn state(conn: &Connection, check: &str) -> String {
    conn.query_row(
        "SELECT state FROM regressions WHERE check_name = ?1",
        [check],
        |row| row.get(0),
    )
    .unwrap()
}

/// During the Dec 14 landings freeze, `client-startup-counts:startup` failed on Linux only. A
/// macOS pass after its first regression ticket closed marked the Linux regression fixed, and
/// moving the check onto the open ticket repairing it kept it fixed. Freeze recovery then took
/// the Linux failure for one nobody owned and refused to wait for the repair.
#[test]
fn a_platform_regression_is_fixed_only_by_a_pass_on_its_platform() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let check = "client-startup-counts:startup";
    let report = RegressionReport {
        platform: Some(Os::Linux),
        ..failing(check, "1111")
    };
    let (first, _) = file(&mut conn, UPKEEP, &report, clock.now()).unwrap();
    clock.advance(60.0);
    close(&mut conn, &first, clock.now());

    clock.advance(60.0);
    passed_on(&mut conn, check, Os::Macos, clock.now());
    assert!(mark_fixed(&conn).unwrap().is_empty());
    assert_eq!(state(&conn, check), "open");

    // A row already marked fixed, as the hub's was, is reopened by a move onto an open ticket.
    conn.execute(
        "UPDATE regressions SET state = 'fixed' WHERE check_name = ?1",
        [check],
    )
    .unwrap();
    let repair = apply(
        &mut conn,
        vec![create("Fix Linux startup", TicketType::Bug, None, &[])],
        clock.now(),
    );
    move_check(&mut conn, WORKER, &name(check), &repair[0], clock.now()).unwrap();
    assert_eq!(state(&conn, check), "reopened");

    clock.advance(60.0);
    close(&mut conn, &repair[0], clock.now());
    clock.advance(60.0);
    passed_on(&mut conn, check, Os::Linux, clock.now());
    assert_eq!(mark_fixed(&conn).unwrap(), [check]);
}

#[test]
fn moving_the_sdk_check_moves_the_pin_and_preserves_both_platforms() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    publish_families(&conn);
    let mut lint = failing("lint:desktop", "1111");
    lint.platform = Some(Os::Linux);
    let (source, _) = file(&mut conn, UPKEEP, &lint, clock.now()).unwrap();
    let mut sdk = failing("sdk:phone", "1111");
    sdk.platform = Some(Os::Macos);
    assert_eq!(
        file(&mut conn, UPKEEP, &sdk, clock.now()).unwrap().0,
        source
    );
    assert_eq!(ticket(&conn, &source).needs_os, Some(Os::Macos));
    // The older SDK regression used the source ticket's OS for proof.
    conn.execute(
        "UPDATE regressions SET platform = NULL WHERE check_name = 'sdk:phone'",
        [],
    )
    .unwrap();
    let target = apply(
        &mut conn,
        vec![create("Fix the SDK", TicketType::Bug, None, &[])],
        clock.now(),
    )
    .remove(0);
    move_check(&mut conn, WORKER, &sdk.check, &target, clock.now()).unwrap();
    assert_eq!(ticket(&conn, &source).needs_os, None);
    assert_eq!(ticket(&conn, &target).needs_os, Some(Os::Macos));

    clock.advance(60.0);
    verified(
        &conn,
        "2222",
        &[("lint:desktop", Os::Macos), ("sdk:phone", Os::Linux)],
        clock.now(),
    );
    assert!(settle(&mut conn, clock.now()).unwrap().is_empty());
    clock.advance(60.0);
    verified(&conn, "3333", &[("lint:desktop", Os::Linux)], clock.now());
    assert_eq!(settle(&mut conn, clock.now()).unwrap(), [source]);
    clock.advance(60.0);
    verified(&conn, "4444", &[("sdk:phone", Os::Macos)], clock.now());
    assert_eq!(settle(&mut conn, clock.now()).unwrap(), [target]);
}

#[test]
fn a_verified_tip_without_the_original_platform_cannot_clear_a_repair() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    publish_families(&conn);
    let check = "lint:desktop";
    let mut lint = failing(check, "1111");
    lint.platform = Some(Os::Macos);
    let (id, _) = file(&mut conn, UPKEEP, &lint, clock.now()).unwrap();
    assert_eq!(ticket(&conn, &id).needs_os, None);
    clock.advance(60.0);
    verified(&conn, "2222", &[(check, Os::Linux)], clock.now());
    assert!(settle(&mut conn, clock.now()).unwrap().is_empty());
    conn.execute("UPDATE tips SET regression_passes = NULL", [])
        .unwrap();
    assert!(settle(&mut conn, clock.now()).unwrap().is_empty());

    clock.advance(60.0);
    close(&mut conn, &id, clock.now());
    clock.advance(60.0);
    verified(&conn, "3333", &[(check, Os::Linux)], clock.now());
    assert!(mark_fixed(&conn).unwrap().is_empty());
    clock.advance(60.0);
    verified(&conn, "4444", &[(check, Os::Macos)], clock.now());
    assert_eq!(mark_fixed(&conn).unwrap(), [check]);
}
