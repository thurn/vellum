//! One ticket per cause of incomplete checks, from new reports and from an older daemon's
//! report per check.

use std::collections::BTreeSet;

use rusqlite::Connection;

use ignite_core::config::Os;
use ignite_core::fakes::FakeClock;
use ignite_core::ids::{CheckName, Commit, MachineId};
use ignite_core::protocol::hub::{
    IncompleteReason, IncompleteReport, MachineRegister, TipState, TipVerified,
};
use ignite_core::protocol::tickets::Status;
use ignite_core::traits::Clock;
use ignite_store::hub::{self, listings, tickets, tips};

use super::super::super::Upkeep;
use super::super::super::clearing::HOLD_SECONDS;
use super::super::super::filing::{Author, Change, UPKEEP};
use super::super::super::tests::{all_tickets, comment_count, start, ticket};
use super::{ROUND_LIMIT, SETTLE_SECONDS, incomplete};

fn report(check: &str, reason: IncompleteReason, output: &str) -> IncompleteReport {
    IncompleteReport {
        check: CheckName::new(check).unwrap(),
        machine: MachineId::new("m-cf83bfb6").unwrap(),
        host: "jarvis".to_owned(),
        platform: None,
        attempts: 1,
        reason,
        commit: Commit::new("7322d1425").unwrap(),
        output: output.to_owned(),
        checks: Vec::new(),
        count: 0,
        product: None,
        holds_tip: false,
    }
}

fn open_titles(conn: &Connection) -> Vec<String> {
    all_tickets(conn, start().now())
        .into_iter()
        .map(|t| t.title)
        .collect()
}

/// One refused build of `rust-tests` held back 1,446 Rust tests, and a daemon that sent one
/// report per check filed 1,446 P1 tickets. The same reports now file one.
#[test]
fn an_older_daemons_report_per_check_of_one_failed_build_files_one_ticket() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let mut tickets = BTreeSet::new();
    for i in 0..1_400 {
        let one = report(
            &format!("rust:rules::t{i}"),
            IncompleteReason::Unreported,
            "a build it needs failed",
        );
        tickets.insert(
            incomplete(&mut conn, UPKEEP, &one, clock.now())
                .unwrap()
                .ticket,
        );
    }
    assert_eq!(tickets.len(), 1, "{tickets:?}");
    let filed = ticket(&conn, tickets.first().unwrap());
    assert!(filed.title.starts_with("Build fails: "), "{}", filed.title);
    assert_eq!(
        filed.defer_until,
        Some(clock.now().plus_seconds(SETTLE_SECONDS))
    );
    assert!(
        filed.body.starts_with("The build of "),
        "the first sentence states the cause: {}",
        filed.body
    );
    assert!(
        !filed.body.contains("ended without reporting"),
        "{}",
        filed.body
    );
}

#[test]
fn a_failed_build_holding_back_1400_checks_files_one_ticket_and_a_second_sighting_adds_to_it() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let mut build = report(
        "rust:build",
        IncompleteReason::BuildFailed,
        "error: building rust-tests for link_iroh enables different features",
    );
    build.product = Some("rust-tests".to_owned());
    build.count = 1_400;
    build.checks = (0..20)
        .map(|i| CheckName::new(format!("rust:t{i}")).unwrap())
        .collect();
    let first = incomplete(&mut conn, UPKEEP, &build, clock.now()).unwrap();
    assert_eq!(first.change, Change::Created);
    let filed = ticket(&conn, &first.ticket);
    assert_eq!(filed.title, "Build fails: rust-tests");
    assert_eq!(filed.priority, 1);
    assert!(filed.body.contains("1400 checks"), "{}", filed.body);
    assert!(
        filed.body.contains("- rust:t19\n- and 1380 more"),
        "{}",
        filed.body
    );
    assert!(
        filed.body.contains("enables different features"),
        "{}",
        filed.body
    );

    // The same report again changes nothing; the same build at a later commit, or holding back
    // another family's checks, adds a comment to the same ticket.
    assert_eq!(
        incomplete(&mut conn, UPKEEP, &build, clock.now())
            .unwrap()
            .change,
        Change::Unchanged
    );
    build.commit = Commit::new("1963793e7").unwrap();
    let second = incomplete(&mut conn, UPKEEP, &build, clock.now()).unwrap();
    assert_eq!(
        (second.ticket.as_str(), second.change),
        (first.ticket.as_str(), Change::Commented)
    );
    build.check = CheckName::new("iroh:build").unwrap();
    build.machine = MachineId::new("m-2").unwrap();
    let third = incomplete(&mut conn, UPKEEP, &build, clock.now()).unwrap();
    assert_eq!(third.ticket, first.ticket);
    assert_eq!(
        open_titles(&conn),
        vec!["Build fails: rust-tests".to_owned()]
    );
}

#[test]
fn invalid_manifest_entries_file_one_ticket_per_family_and_message() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    // As an older daemon worded them, one report per check.
    let unresolved = |check: &str, why: &str| {
        report(
            check,
            IncompleteReason::Unreported,
            &format!("the inputs of {check} cannot be resolved: invalid: {why}"),
        )
    };
    let bench = unresolved(
        "allocations:bench",
        "crate-closure: the check belongs to no package",
    );
    let search = unresolved(
        "allocations:search",
        "crate-closure: the check belongs to no package",
    );
    let docs = unresolved("source:citations", "docs/*.json: matches no tracked file");
    let a = incomplete(&mut conn, UPKEEP, &bench, clock.now()).unwrap();
    let b = incomplete(&mut conn, UPKEEP, &search, clock.now()).unwrap();
    let c = incomplete(&mut conn, UPKEEP, &docs, clock.now()).unwrap();
    assert_eq!(a.ticket, b.ticket, "one family and message is one ticket");
    assert_ne!(a.ticket, c.ticket);
    let filed = ticket(&conn, &a.ticket);
    assert_eq!(filed.title, "Manifest entry is invalid: allocations");
    assert!(
        filed
            .body
            .starts_with("The manifest entry of allocations is invalid"),
        "{}",
        filed.body
    );
    // A new daemon names the reason and lists the checks in one report.
    let mut listed = report(
        "allocations:bench",
        IncompleteReason::InvalidEntry,
        "invalid: crate-closure: the check belongs to no package",
    );
    listed.commit = Commit::new("1963793e7").unwrap();
    listed.checks = vec![bench.check.clone(), search.check.clone()];
    let d = incomplete(&mut conn, UPKEEP, &listed, clock.now()).unwrap();
    assert_eq!((d.ticket, d.change), (a.ticket, Change::Commented));
}

/// An older daemon reported a check listed without a calibration digest as an invalid manifest
/// entry, and workers closed three such tickets with nothing to change, because the next listing
/// printed a digest. Such a report now files the ticket for checks left unreported, which waits
/// before a worker may claim it and closes when the checks report again.
#[test]
fn an_older_daemons_missing_calibration_digest_is_not_an_invalid_entry() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let uncalibrated = report(
        "counts:rollouts",
        IncompleteReason::InvalidEntry,
        "invalid: counts:rollouts has no calibration digest",
    );
    let filed = incomplete(&mut conn, UPKEEP, &uncalibrated, clock.now()).unwrap();
    let filed = ticket(&conn, &filed.ticket);
    assert_eq!(filed.title, "Checks stay incomplete: counts");
    assert_eq!(
        filed.defer_until,
        Some(clock.now().plus_seconds(SETTLE_SECONDS))
    );
}

#[test]
fn a_command_that_leaves_checks_unreported_files_one_ticket_per_family() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let mut one = report(
        "rust:a",
        IncompleteReason::Unreported,
        "thread 'main' panicked at src/lib.rs:4:5:\nharness died",
    );
    one.attempts = 3;
    let mut other = one.clone();
    other.check = CheckName::new("rust:b").unwrap();
    let a = incomplete(&mut conn, UPKEEP, &one, clock.now()).unwrap();
    let b = incomplete(&mut conn, UPKEEP, &other, clock.now()).unwrap();
    assert_eq!(a.ticket, b.ticket);
    let filed = ticket(&conn, &a.ticket);
    assert_eq!(filed.title, "Checks stay incomplete: rust");
    assert!(
        filed
            .body
            .starts_with("The command of rust ended without reporting 1 check in each of 3"),
        "{}",
        filed.body
    );
}

#[test]
fn a_run_with_30_causes_files_at_most_six_tickets() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    for i in 0..30 {
        let cause = report(
            &format!("markdown:doc{i}"),
            IncompleteReason::InvalidEntry,
            &format!("invalid: docs/part{i}/*.md: matches no tracked file"),
        );
        incomplete(&mut conn, UPKEEP, &cause, clock.now()).unwrap();
    }
    let filed = all_tickets(&conn, clock.now());
    assert_eq!(filed.len(), ROUND_LIMIT + 1, "{:?}", open_titles(&conn));
    let overflow = filed
        .iter()
        .find(|t| t.title.starts_with("Too many causes"))
        .expect("one ticket for the causes left out");
    assert!(overflow.body.contains("part5"), "{}", overflow.body);
    assert_eq!(
        comment_count(&conn, &overflow.id.to_string()),
        30 - ROUND_LIMIT - 1
    );

    // A cause that already has an open ticket still adds to it in a later run.
    let mut again = report(
        "markdown:doc0",
        IncompleteReason::InvalidEntry,
        "invalid: docs/part0/*.md: matches no tracked file",
    );
    again.commit = Commit::new("1963793e7").unwrap();
    assert_eq!(
        incomplete(&mut conn, UPKEEP, &again, clock.now())
            .unwrap()
            .change,
        Change::Commented
    );
}

/// A failed build that the tip waits on keeps `master` where it is, so its ticket is filed open
/// for the pool; one that holds back only checks run after `master` moved waits for a person.
#[test]
fn a_failed_build_is_filed_open_only_when_the_tip_waits_on_it() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let mut build = report("b3d:build", IncompleteReason::BuildFailed, "link failed");
    build.product = Some("b3d".to_owned());
    build.checks = vec![CheckName::new("b3d-test:faces").unwrap()];
    build.holds_tip = true;
    let held = incomplete(&mut conn, UPKEEP, &build, clock.now()).unwrap();
    assert_eq!(ticket(&conn, &held.ticket).status, Status::Open);
    assert!(tickets::ready(&conn, clock.now()).unwrap().is_empty());

    let mut after = report("rust:build", IncompleteReason::BuildFailed, "link failed");
    after.product = Some("rust-tests".to_owned());
    let waits = incomplete(&mut conn, UPKEEP, &after, clock.now()).unwrap();
    assert_ne!(waits.ticket, held.ticket);
    assert_eq!(ticket(&conn, &waits.ticket).status, Status::PendingApproval);

    // A later tip that waits on the same build releases its ticket without resetting the wait.
    clock.advance(600.0);
    after.commit = Commit::new("1963793e7").unwrap();
    after.holds_tip = true;
    let again = incomplete(&mut conn, UPKEEP, &after, clock.now()).unwrap();
    assert_eq!(
        (again.ticket.as_str(), again.change),
        (waits.ticket.as_str(), Change::Commented)
    );
    assert_eq!(ticket(&conn, &waits.ticket).status, Status::Open);
    assert!(passes(&mut conn, &clock, SETTLE_SECONDS - 1_200.0).is_empty());
    assert!(tickets::ready(&conn, clock.now()).unwrap().is_empty());

    // Neither build has recovered. Both tickets are claimable once the original wait expires.
    assert!(passes(&mut conn, &clock, 600.0).is_empty());
    clock.advance(1.0);
    let ready = tickets::ready(&conn, clock.now()).unwrap();
    assert_eq!(ready.len(), 2);
    assert!(ready.iter().any(|id| id.as_str() == held.ticket));
    assert!(ready.iter().any(|id| id.as_str() == waits.ticket));
}

/// Runs upkeep passes ten minutes apart for `seconds` and returns the tickets they closed.
fn passes(conn: &mut Connection, clock: &FakeClock, seconds: f64) -> Vec<String> {
    let mut upkeep = Upkeep::new(None).unwrap();
    let mut closed = Vec::new();
    let mut waited = 0.0;
    while waited < seconds {
        clock.advance(600.0);
        waited += 600.0;
        closed.extend(upkeep.pass(conn, clock.now()).unwrap().tickets_closed);
    }
    closed
}

/// The `client-interface` family could not be listed at one tip because of a stale corpus file,
/// which the next landing corrected. A worker claimed the ticket before any later tip listed the
/// family, and found nothing to do.
fn unlisted_family() -> IncompleteReport {
    let mut unlisted = report(
        "client-interface:listing",
        IncompleteReason::Unreported,
        "the family client-interface could not be listed; see /tmp/runs/0179/output.log",
    );
    unlisted.holds_tip = true;
    unlisted.commit = Commit::new("3125fbda").unwrap();
    unlisted
}

#[test]
fn a_cause_with_no_reason_waits_before_a_worker_may_claim_it() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let filed = incomplete(&mut conn, UPKEEP, &unlisted_family(), clock.now()).unwrap();
    let waiting = ticket(&conn, &filed.ticket);
    assert_eq!(waiting.status, Status::Open);
    assert_eq!(
        waiting.defer_until,
        Some(clock.now().plus_seconds(SETTLE_SECONDS))
    );
}

/// Each failed build blocked a family's listing. The family could list again by the time
/// workers investigated, including after the same product's ticket had been closed before.
#[test]
fn a_build_failure_that_clears_closes_its_new_or_reopened_ticket_before_dispatch() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let mut build = report(
        "rust:listing",
        IncompleteReason::BuildFailed,
        "The build of rust-tests failed, so rust could not be listed.",
    );
    build.product = Some("rust-tests".to_owned());
    build.holds_tip = true;
    let filed = incomplete(&mut conn, UPKEEP, &build, clock.now()).unwrap();
    assert_eq!(filed.change, Change::Created);
    assert!(tickets::ready(&conn, clock.now()).unwrap().is_empty());

    assert!(passes(&mut conn, &clock, 600.0).is_empty());
    listings::put(
        &conn,
        "rust",
        "h1",
        "[]",
        "m-cf83bfb6",
        &clock.now().to_string(),
    )
    .unwrap();
    assert_eq!(passes(&mut conn, &clock, 600.0), vec![filed.ticket.clone()]);

    // A later failure reopens the same ticket after its original wait has expired.
    clock.advance(SETTLE_SECONDS);
    build.commit = Commit::new("1963793e7").unwrap();
    let again = incomplete(&mut conn, UPKEEP, &build, clock.now()).unwrap();
    assert_eq!(
        (again.ticket.as_str(), again.change),
        (filed.ticket.as_str(), Change::Reopened)
    );
    assert!(tickets::ready(&conn, clock.now()).unwrap().is_empty());
    assert!(passes(&mut conn, &clock, 600.0).is_empty());

    listings::put(
        &conn,
        "rust",
        "h2",
        "[]",
        "m-cf83bfb6",
        &clock.now().to_string(),
    )
    .unwrap();
    assert_eq!(passes(&mut conn, &clock, 600.0), vec![filed.ticket.clone()]);
    let reason = ticket(&conn, &filed.ticket).close_reason.unwrap();
    assert!(reason.contains("rust:listing"), "{reason}");
}

#[test]
fn a_family_that_lists_again_closes_its_ticket_with_no_worker_sent() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let filed = incomplete(&mut conn, UPKEEP, &unlisted_family(), clock.now()).unwrap();
    assert!(passes(&mut conn, &clock, 1_200.0).is_empty());

    // A machine lists the family at a later commit.
    let at = clock.now().to_string();
    listings::put(&conn, "client-interface", "h2", "[]", "m-cf83bfb6", &at).unwrap();
    assert!(passes(&mut conn, &clock, 600.0).is_empty());
    // The settling wait would have ended during the hour the clear must last; it now lasts
    // until the ticket closes.
    let waiting = ticket(&conn, &filed.ticket);
    assert!(
        waiting
            .defer_until
            .is_some_and(|until| until >= clock.now().plus_seconds(HOLD_SECONDS)),
        "{:?}",
        waiting.defer_until
    );
    assert_eq!(
        passes(&mut conn, &clock, HOLD_SECONDS + 600.0),
        vec![filed.ticket.clone()]
    );
    let reason = ticket(&conn, &filed.ticket).close_reason.unwrap();
    assert!(reason.contains("client-interface:listing"), "{reason}");
}

#[test]
fn a_later_tip_verifying_clears_the_checks_a_cause_held_back() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let mut counts = report(
        "counts:rollouts",
        IncompleteReason::Unreported,
        "bench: verifier m-cf83bfb6, calibration at 16ee17a154f2",
    );
    counts.attempts = 3;
    counts.holds_tip = true;
    let filed = incomplete(&mut conn, UPKEEP, &counts, clock.now()).unwrap();
    assert!(passes(&mut conn, &clock, 2.0 * HOLD_SECONDS).is_empty());

    clock.advance(60.0);
    tips::seen(&conn, "1963793e7", clock.now()).unwrap();
    tips::verified(
        &conn,
        &TipVerified {
            commit: Commit::new("1963793e7").unwrap(),
            machine: MachineId::new("m-2c8c786b").unwrap(),
            state: TipState::Verified,
            regression_passes: None,
            regression_absences: None,
            regression_listed: None,
            failed_descendant: None,
            failure: None,
        },
        clock.now(),
    )
    .unwrap();
    assert_eq!(
        passes(&mut conn, &clock, HOLD_SECONDS + 600.0),
        vec![filed.ticket.clone()]
    );
    let reason = ticket(&conn, &filed.ticket).close_reason.unwrap();
    assert!(reason.contains("tip 1963793e7"), "{reason}");
}

/// A `client-interface` family, which macOS and Linux workers can both run, did not list some
/// checks on the Mac `jarvis`. Its ticket was pinned to `jarvis` and to macOS while `jarvis` was
/// over its limit of build tickets, so no other worker could take it. A cause about the commit
/// now files with neither pin, even from a registered machine, while a command that cannot run on
/// a machine keeps both.
#[test]
fn only_a_cause_about_the_machine_pins_its_ticket_to_it() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let machine = MachineId::new("m-cf83bfb6").unwrap();
    hub::fleet::register(
        &conn,
        &MachineRegister {
            machine: machine.clone(),
            name: "jarvis".to_owned(),
            os: Os::Macos,
            cores: 18,
            memory_mb: 65536,
            families: Vec::new(),
            version: "abc1234".to_owned(),
        },
        clock.now(),
    )
    .unwrap();
    let author = Author {
        actor: "ignite-daemon",
        machine: machine.as_str(),
    };
    let file = |conn: &mut Connection, reason, output: &str| {
        let mut sent = report("client-interface:hand-spec", reason, output);
        sent.platform = Some(Os::Macos);
        let filed = incomplete(conn, author, &sent, clock.now()).unwrap();
        ticket(conn, &filed.ticket)
    };

    let unlisted = file(
        &mut conn,
        IncompleteReason::NotListed,
        "the family listed without the check",
    );
    assert!(
        unlisted.labels.iter().all(|l| !l.starts_with("machine:")),
        "{:?}",
        unlisted.labels
    );
    assert_eq!(unlisted.needs_os, None);

    let cannot = file(
        &mut conn,
        IncompleteReason::CannotRun,
        "no display on this machine",
    );
    assert!(
        cannot.labels.contains(&"machine:jarvis".to_owned()),
        "{:?}",
        cannot.labels
    );
    assert_eq!(cannot.needs_os, Some(Os::Macos));
}

/// A `counts` cause that holds the tip at `commit`, as jarvis reported it.
fn counts_at(commit: &str) -> IncompleteReport {
    let mut counts = report(
        "counts:champion",
        IncompleteReason::Unreported,
        "the startup count script failed with exit code 101",
    );
    counts.commit = Commit::new(commit).unwrap();
    counts.holds_tip = true;
    counts
}

#[test]
fn a_report_from_a_tip_before_the_fixing_landing_does_not_reopen_its_ticket() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let filed = incomplete(&mut conn, UPKEEP, &counts_at("7954f812e"), clock.now()).unwrap();
    clock.advance(60.0);
    tips::seen(&conn, "7a3bacfb4", clock.now()).unwrap();
    clock.advance(600.0);
    let landed = clock.now().to_string();
    conn.execute(
        "UPDATE tickets SET status = 'closed', closed_at = ?2, landed_at = ?2 WHERE id = ?1",
        rusqlite::params![filed.ticket, landed],
    )
    .unwrap();

    // Tip verification of the tip before the landing ends after the landing.
    clock.advance(600.0);
    let stale = incomplete(&mut conn, UPKEEP, &counts_at("7a3bacfb4"), clock.now()).unwrap();
    assert_eq!(
        (stale.ticket.as_str(), stale.change),
        (filed.ticket.as_str(), Change::Unchanged)
    );
    assert_eq!(ticket(&conn, &filed.ticket).status, Status::Closed);

    // A tip seen after the landing holds the fix, so the fault there is back.
    tips::seen(&conn, "bcc6e618e", clock.now()).unwrap();
    clock.advance(600.0);
    let back = incomplete(&mut conn, UPKEEP, &counts_at("bcc6e618e"), clock.now()).unwrap();
    assert_eq!(back.change, Change::Reopened);
    assert_ne!(ticket(&conn, &filed.ticket).status, Status::Closed);
}

#[test]
fn a_clear_seen_after_the_settling_wait_still_keeps_workers_off_until_it_closes() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let filed = incomplete(&mut conn, UPKEEP, &counts_at("7954f812e"), clock.now()).unwrap();
    assert!(passes(&mut conn, &clock, SETTLE_SECONDS + 600.0).is_empty());
    assert!(ticket(&conn, &filed.ticket).defer_until < Some(clock.now()));

    let verify = |conn: &Connection, commit: &str, now| {
        tips::seen(conn, commit, now).unwrap();
        tips::verified(
            conn,
            &TipVerified {
                commit: Commit::new(commit).unwrap(),
                machine: MachineId::new("m-2c8c786b").unwrap(),
                state: TipState::Verified,
                regression_passes: None,
                regression_absences: None,
                regression_listed: None,
                failed_descendant: None,
                failure: None,
            },
            now,
        )
        .unwrap();
    };
    verify(&conn, "1963793e7", clock.now());
    assert!(passes(&mut conn, &clock, 600.0).is_empty());
    let waiting = ticket(&conn, &filed.ticket);
    assert!(
        waiting
            .defer_until
            .is_some_and(|until| until >= clock.now().plus_seconds(HOLD_SECONDS - 600.0)),
        "{:?}",
        waiting.defer_until
    );

    // The fault comes back at a later tip: the wait added for the clear ends.
    clock.advance(60.0);
    tips::seen(&conn, "2a6f0c41b", clock.now()).unwrap();
    incomplete(&mut conn, UPKEEP, &counts_at("2a6f0c41b"), clock.now()).unwrap();
    assert!(passes(&mut conn, &clock, 600.0).is_empty());
    let back = ticket(&conn, &filed.ticket);
    assert_eq!((back.status, back.defer_until), (Status::Open, None));
}

fn register_host(conn: &Connection, id: &str, name: &str, os: Os, clock: &FakeClock) -> MachineId {
    let machine = MachineId::new(id).unwrap();
    hub::fleet::register(
        conn,
        &MachineRegister {
            machine: machine.clone(),
            name: name.to_owned(),
            os,
            cores: 16,
            memory_mb: 32768,
            families: Vec::new(),
            version: "abc1234".to_owned(),
        },
        clock.now(),
    )
    .unwrap();
    machine
}

fn auto_clear_at(
    conn: &mut Connection,
    clock: &FakeClock,
    machine: &MachineId,
    commit: &str,
    ticket_id: &str,
) {
    clock.advance(60.0);
    tips::seen(conn, commit, clock.now()).unwrap();
    tips::verified(
        conn,
        &TipVerified {
            commit: Commit::new(commit).unwrap(),
            machine: machine.clone(),
            state: TipState::Verified,
            regression_passes: None,
            regression_absences: None,
            regression_listed: None,
            failed_descendant: None,
            failure: None,
        },
        clock.now(),
    )
    .unwrap();
    let closed = passes(conn, clock, HOLD_SECONDS + 600.0);
    assert!(closed.contains(&ticket_id.to_owned()), "{closed:?}");
    assert_eq!(ticket(conn, ticket_id).status, Status::Closed);
}

#[test]
fn auto_cleared_legacy_pinned_build_failure_reopens_without_obsolete_pins() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let multivac = register_host(&conn, "m-11111111", "multivac", Os::Macos, &clock);
    let cygnus = register_host(&conn, "m-22222222", "cygnus", Os::Linux, &clock);
    let multivac_author = Author {
        actor: "ignite-daemon",
        machine: multivac.as_str(),
    };
    let cygnus_author = Author {
        actor: "ignite-daemon",
        machine: cygnus.as_str(),
    };

    let mut build = report(
        "rust:build",
        IncompleteReason::BuildFailed,
        "error: failed to compile rust-tests",
    );
    build.machine = multivac.clone();
    build.host = "multivac".to_owned();
    build.product = Some("rust-tests".to_owned());
    build.holds_tip = true;
    build.commit = Commit::new("11111111a").unwrap();

    let first = incomplete(&mut conn, multivac_author, &build, clock.now()).unwrap();
    assert_eq!(first.change, Change::Created);

    // Simulate a legacy build ticket filed before portable pinning, carrying automatic host and
    // OS restrictions alongside an unrelated label.
    let mut legacy_labels = ticket(&conn, &first.ticket).labels;
    legacy_labels.push("machine:multivac".to_owned());
    legacy_labels.push("custom-label".to_owned());
    conn.execute(
        "UPDATE tickets SET labels = ?2, needs_os = 'macos' WHERE id = ?1",
        rusqlite::params![first.ticket, serde_json::to_string(&legacy_labels).unwrap()],
    )
    .unwrap();

    auto_clear_at(&mut conn, &clock, &multivac, "22222222b", &first.ticket);

    // The same build failure returns on a different host.
    clock.advance(60.0);
    let mut returned = build;
    returned.machine = cygnus.clone();
    returned.host = "cygnus".to_owned();
    returned.commit = Commit::new("33333333c").unwrap();
    let back = incomplete(&mut conn, cygnus_author, &returned, clock.now()).unwrap();
    assert_eq!(
        (back.ticket.as_str(), back.change),
        (first.ticket.as_str(), Change::Reopened)
    );

    let reopened = ticket(&conn, &first.ticket);
    assert_eq!(reopened.status, Status::Open);
    assert!(
        reopened.labels.iter().all(|l| !l.starts_with("machine:")),
        "{:?}",
        reopened.labels
    );
    assert_eq!(reopened.needs_os, None);
    for expected in ["incomplete", "check:rust", "hub", "custom-label"] {
        assert!(
            reopened.labels.contains(&expected.to_owned()),
            "missing {expected} in {:?}",
            reopened.labels
        );
    }
    assert_eq!(
        reopened.defer_until,
        Some(clock.now().plus_seconds(SETTLE_SECONDS))
    );

    // Host-specific control: an auto-cleared CannotRun fault keeps its machine and OS pins.
    let mut cannot = report(
        "client-interface:hand-spec",
        IncompleteReason::CannotRun,
        "no display on this machine",
    );
    cannot.machine = multivac.clone();
    cannot.host = "multivac".to_owned();
    cannot.platform = Some(Os::Macos);
    cannot.holds_tip = true;
    cannot.commit = Commit::new("44444444d").unwrap();
    let host_first = incomplete(&mut conn, multivac_author, &cannot, clock.now()).unwrap();
    assert_eq!(host_first.change, Change::Created);

    auto_clear_at(
        &mut conn,
        &clock,
        &multivac,
        "55555555e",
        &host_first.ticket,
    );

    clock.advance(60.0);
    cannot.commit = Commit::new("66666666f").unwrap();
    let host_back = incomplete(&mut conn, multivac_author, &cannot, clock.now()).unwrap();
    assert_eq!(
        (host_back.ticket.as_str(), host_back.change),
        (host_first.ticket.as_str(), Change::Reopened)
    );
    let host_reopened = ticket(&conn, &host_first.ticket);
    assert!(
        host_reopened
            .labels
            .contains(&"machine:multivac".to_owned()),
        "{:?}",
        host_reopened.labels
    );
    assert_eq!(host_reopened.needs_os, Some(Os::Macos));
}

#[path = "stuck_incomplete_sweep_tests.rs"]
mod sweep;
