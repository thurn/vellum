//! A pass that finds no new flaky record and no new fix outcome skips the scans of both remedy
//! steps, which a `meta` mark per step shows. A new record is handled on the next pass.

use rusqlite::{Connection, params};

use ignite_core::config::Rules;
use ignite_core::time::Timestamp;
use ignite_core::traits::Clock;
use ignite_store::hub::{self, checks, fix_outcomes, meta};

use super::tests::{list_check, start};
use super::{flaky, invalid_checks};
use crate::upkeep::guard_tests::flaky as report;

fn add_close(conn: &Connection, seq: i64, check: &str, now: Timestamp) {
    conn.execute(
        "INSERT INTO check_fix_outcomes
            (close_seq, check_name, ticket, at, outcome, source, first_bad, fixing_commit, remedy_ticket)
         VALUES (?1, ?2, 'REG01', ?3, 'test-only', 'regression', 'aaaa', 'bbbb', '')",
        params![seq, check, now.to_string()],
    )
    .unwrap();
}

fn unfiled(conn: &Connection) -> i64 {
    conn.query_row("SELECT count(*) FROM flaky WHERE filed IS NULL", [], |r| {
        r.get(0)
    })
    .unwrap()
}

#[test]
fn a_pass_with_nothing_new_skips_the_flaky_scan_and_a_new_flake_is_handled() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let rules = Rules::default();
    list_check(&mut conn, "rust:a");
    list_check(&mut conn, "rust:b");

    checks::record_flaky(&conn, &report("rust:a", "aaaa", "m-1:run-1"), clock.now()).unwrap();
    let first = flaky::handle(&mut conn, &rules, clock.now()).unwrap();
    assert_eq!(first.filed.len(), 1);
    // The first pass changed what the mark counts, so the next one reads once more and then
    // keeps the settled mark.
    let settle = flaky::handle(&mut conn, &rules, clock.now()).unwrap();
    assert!(settle.filed.is_empty());
    let settled = meta::mark(&conn, flaky::MARK).unwrap();
    assert_eq!(
        settled.as_deref(),
        Some(checks::pending_flakes_mark(&conn).unwrap().as_str())
    );

    // Nothing new: the pass returns at once and leaves the mark alone.
    let idle = flaky::handle(&mut conn, &rules, clock.now()).unwrap();
    assert!(idle.filed.is_empty() && idle.switched_off.is_empty());
    assert_eq!(meta::mark(&conn, flaky::MARK).unwrap(), settled);

    // A pending flake that the stored mark already covers is not read: the scan did not run.
    checks::record_flaky(&conn, &report("rust:b", "bbbb", "m-1:run-2"), clock.now()).unwrap();
    let covered = checks::pending_flakes_mark(&conn).unwrap();
    meta::set_mark(&conn, flaky::MARK, &covered).unwrap();
    let skipped = flaky::handle(&mut conn, &rules, clock.now()).unwrap();
    assert!(skipped.filed.is_empty());
    assert_eq!(unfiled(&conn), 1);

    // A flake the mark does not cover is handled on the next pass.
    checks::record_flaky(&conn, &report("rust:b", "cccc", "m-1:run-3"), clock.now()).unwrap();
    let handled = flaky::handle(&mut conn, &rules, clock.now()).unwrap();
    assert_eq!(handled.filed.len(), 1);
    assert_eq!(unfiled(&conn), 0);
}

#[test]
fn gate_outcomes_never_file_a_regression_remedy() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    list_check(&mut conn, "rust:a");
    add_close(&conn, 1, "rust:a", clock.now());
    for (seq, table) in [(2, "check_fix_outcomes"), (3, "gate_fix_outcomes")] {
        conn.execute(
            &format!("INSERT INTO {table}
                (close_seq,check_name,ticket,at,outcome,source,first_bad,fixing_commit,remedy_ticket)
             VALUES (?1,'rust:a','REG02',?2,'test-only','gate','aaaa','bbbb','')"),
            params![seq, clock.now().to_string()],
        ).unwrap();
    }
    let handled = invalid_checks::regressions(&mut conn, &Rules::default(), clock.now()).unwrap();
    assert!(handled.filed.is_empty() && handled.switched_off.is_empty());
    assert_eq!(fix_outcomes::pending_remedy_mark(&conn).unwrap(), "2|0");
}

#[test]
fn a_pass_with_no_new_fix_outcome_skips_the_scan_and_a_new_one_is_handled() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let rules = Rules::default();
    list_check(&mut conn, "rust:a");
    list_check(&mut conn, "rust:b");

    // One test-only close is acknowledged without a ticket.
    add_close(&conn, 1, "rust:a", clock.now());
    let first = invalid_checks::regressions(&mut conn, &rules, clock.now()).unwrap();
    assert!(first.filed.is_empty());
    // Acknowledging the outcome changed what the mark counts, so the next pass reads once more
    // and then keeps the settled mark.
    let settle = invalid_checks::regressions(&mut conn, &rules, clock.now()).unwrap();
    assert!(settle.filed.is_empty());
    let settled = meta::mark(&conn, invalid_checks::REGRESSIONS_MARK).unwrap();
    assert_eq!(
        settled.as_deref(),
        Some(fix_outcomes::pending_remedy_mark(&conn).unwrap().as_str())
    );

    let idle = invalid_checks::regressions(&mut conn, &rules, clock.now()).unwrap();
    assert!(idle.filed.is_empty() && idle.switched_off.is_empty());
    assert_eq!(
        meta::mark(&conn, invalid_checks::REGRESSIONS_MARK).unwrap(),
        settled
    );

    // An outcome that the stored mark already covers is not read: the scan did not run.
    add_close(&conn, 2, "rust:a", clock.now());
    let covered = fix_outcomes::pending_remedy_mark(&conn).unwrap();
    meta::set_mark(&conn, invalid_checks::REGRESSIONS_MARK, &covered).unwrap();
    let skipped = invalid_checks::regressions(&mut conn, &rules, clock.now()).unwrap();
    assert!(skipped.filed.is_empty());

    // One the mark does not cover is handled on the next pass, together with the covered one.
    add_close(&conn, 3, "rust:a", clock.now());
    let handled = invalid_checks::regressions(&mut conn, &rules, clock.now()).unwrap();
    assert_eq!(handled.filed.len(), 2);
}

fn add_outcome(conn: &Connection, seq: i64, outcome: &str, ticket: &str, at: Timestamp) {
    conn.execute(
        "INSERT INTO check_fix_outcomes
            (close_seq, check_name, ticket, at, outcome, source, first_bad, fixing_commit,
             remedy_ticket)
         VALUES (?1, 'rust:a', ?2, ?3, ?4, 'regression', ?5, ?6,
                 CASE WHEN ?4 = 'test-only' THEN '' END)",
        params![
            seq,
            ticket,
            at.to_string(),
            outcome,
            format!("bad{seq}"),
            format!("fix{seq}")
        ],
    )
    .unwrap();
}

fn tickets_filed(conn: &Connection) -> Vec<String> {
    let mut query = conn
        .prepare("SELECT body FROM tickets ORDER BY id")
        .unwrap();
    query
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn only_a_second_test_only_close_in_thirty_days_files_and_names_both() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let rules = Rules::default();
    list_check(&mut conn, "rust:a");
    let now = clock.now();
    let day = 86_400.0;

    // A harness close is acknowledged and neither files nor counts toward a pattern.
    add_outcome(&conn, 1, "harness", "HARN1", now.plus_seconds(-day));
    // A test-only close older than the window does not count either.
    add_outcome(
        &conn,
        2,
        "test-only",
        "OLD01",
        now.plus_seconds(-31.0 * day),
    );
    add_outcome(&conn, 3, "test-only", "REG01", now.plus_seconds(-2.0 * day));
    let first = invalid_checks::regressions(&mut conn, &rules, now).unwrap();
    assert!(first.filed.is_empty(), "closes 2 and 3 are each alone");

    add_outcome(&conn, 4, "test-only", "REG02", now.plus_seconds(-day));
    let second = invalid_checks::regressions(&mut conn, &rules, now).unwrap();
    assert_eq!(second.filed.len(), 1);
    let bodies = tickets_filed(&conn);
    let body = bodies.last().unwrap();
    for text in ["REG02", "bad4", "fix4", "REG01", "bad3", "fix3"] {
        assert!(body.contains(text), "{text} missing from {body}");
    }
}

fn enabled_weekly(conn: &Connection) -> ignite_core::tipround::shared::Policy {
    use ignite_core::tipround::shared::Policy;
    let mut policy = Policy {
        family_shares: true,
        rotation: ["unit".into()].into(),
        behavior_paths: ["scenarios".into()].into(),
        preserve_prefixes: ["unit:generated".into()].into(),
        ..Policy::default()
    };
    policy.candidate.enabled = true;
    hub::candidate_round::publish(conn, &policy).unwrap();
    policy
}

fn weekly_evidence(conn: &mut Connection, now: Timestamp) {
    for name in [
        "unit:test",
        "unit:product",
        "unit:auto",
        "unit:manual",
        "unit:long",
        "unit:short",
        "unit:generated_case",
        "other:moved",
        "source:guard",
    ] {
        list_check(conn, name);
    }
    for name in [
        "unit:test",
        "unit:product",
        "other:moved",
        "unit:generated_case",
        "source:guard",
    ] {
        add_close(conn, 1, name, now);
        conn.execute(
            "INSERT INTO gate_fix_outcomes(close_seq,check_name,ticket,at,outcome,source)
            VALUES(2,?1,'REG02',?2,'test-only','gate')",
            params![name, now.to_string()],
        )
        .unwrap();
    }
    conn.execute(
        "INSERT INTO gate_fix_outcomes(close_seq,check_name,ticket,at,outcome,source)
        VALUES(3,'unit:product','REG03',?1,'product','gate')",
        [now.to_string()],
    )
    .unwrap();
    for (check, actor) in [("unit:auto", "candidate"), ("unit:manual", "operator")] {
        conn.execute(
            "INSERT INTO check_state_changes(check_name,state,previous,actor,machine,note,at)
            VALUES(?1,'off','on',?2,'host','failed',?3)",
            params![check, actor, now.to_string()],
        )
        .unwrap();
    }
    for (check, days) in [("unit:long", 60.), ("unit:short", 59.)] {
        conn.execute(
            "INSERT INTO nightly_streak VALUES(?1,?2,?3)",
            params![
                check,
                now.plus_seconds(-days * 86400.).to_string(),
                now.to_string()
            ],
        )
        .unwrap();
    }
}

#[test]
fn weekly_combines_candidates_with_gate_and_nightly_evidence_once() {
    let mut conn = hub::open_in_memory().unwrap();
    let now = start().now();
    let mut policy = enabled_weekly(&conn);
    let rules = Rules::default();
    weekly_evidence(&mut conn, now);
    let opened = invalid_checks::review(&mut conn, &rules, now).unwrap();
    assert_eq!(opened.filed.len(), 2);
    let mut texts = Vec::new();
    for filed in opened.filed {
        let t = hub::tickets::load(&conn, &filed.ticket).unwrap().unwrap();
        assert!(t.labels.iter().any(|l| l == "tier:light"));
        assert!(
            t.title.starts_with(super::triage::TITLE_PREFIX),
            "{}",
            t.title
        );
        texts.push(proposed(&conn, &filed.ticket));
    }
    let unit = texts.iter().find(|t| t.contains("unit:test")).unwrap();
    for name in ["unit:test", "unit:auto", "unit:long"] {
        assert!(unit.contains(name));
    }
    for name in [
        "unit:short",
        "unit:product",
        "unit:manual",
        "unit:generated_case",
        "source:guard",
        "other:moved",
    ] {
        assert!(!unit.contains(name));
    }
    assert!(
        invalid_checks::review(&mut conn, &rules, now.plus_seconds(6. * 86400.))
            .unwrap()
            .filed
            .is_empty()
    );
    assert!(
        invalid_checks::review(&mut conn, &rules, now.plus_seconds(7. * 86400.))
            .unwrap()
            .filed
            .is_empty()
    );
    policy.family_shares = false;
    hub::candidate_round::publish(&conn, &policy).unwrap();
    assert!(
        invalid_checks::review(&mut conn, &rules, now)
            .unwrap()
            .filed
            .is_empty()
    );
}

#[test]
fn weekly_preserves_the_only_behavior_with_another_side_or_a_scoped_gate() {
    let mut conn = hub::open_in_memory().unwrap();
    let now = start().now();
    enabled_weekly(&conn);
    for name in ["scenarios:one/draw/you", "scenarios:two/draw/you"] {
        list_check(&mut conn, name);
        add_close(&conn, 1, name, now);
        add_close(&conn, 2, name, now);
    }
    for (name, stage) in [
        ("scenarios:one/draw/them", "tipafter"),
        ("scenarios:one/block/you", "gate"),
        ("scenarios:two/block/you", "tipafter"),
    ] {
        list_check(&mut conn, name);
        conn.execute(
            "INSERT INTO check_run_days VALUES(?1,?2,?3,1,0,1.)",
            params![now.day(), name, stage],
        )
        .unwrap();
    }
    let opened = invalid_checks::review(&mut conn, &Rules::default(), now).unwrap();
    assert_eq!(opened.filed.len(), 1);
    let t = proposed(&conn, &opened.filed[0].ticket);
    assert!(t.contains("scenarios:two/draw/you"));
    assert!(!t.contains("scenarios:one/"));
}

/// The checks the weekly deletion batch proposed on `ticket`, a family's triage ticket, as its
/// comments name them.
fn proposed(conn: &rusqlite::Connection, ticket: &str) -> String {
    let mut select = conn
        .prepare("SELECT text FROM comments WHERE ticket = ?1 ORDER BY n")
        .unwrap();
    let texts: Vec<String> = select
        .query_map([ticket], |row| row.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    texts.join("\n")
}

#[test]
fn the_ledger_requires_independent_confirmation_and_follows_a_rename() {
    use hub::retirements::{self, Retirement};
    let conn = hub::open_in_memory().unwrap();
    let mut policy = enabled_weekly(&conn);
    let now = start().now();
    let old = "unit:old";
    hub::listings::put(&conn,"unit","hash",r#"{"checks":[{"check":"unit:old","location":"identity"},{"check":"unit:other","digest":"shared"},{"check":"unit:different","digest":"shared"}]}"#,"machine",&now.to_string()).unwrap();
    retirements::record(
        &conn,
        &Retirement {
            check: old,
            ticket: "AB123",
            commit: "abcd",
            actor: "operator",
            machine: "host",
            note: "Removed obsolete test",
            evidence: retirements::CANDIDATE_LISTING,
            at: now,
        },
    )
    .unwrap();
    let read = || retirements::page(&conn, "unit", "", 20).unwrap();
    assert!(read().names.is_empty());
    retirements::confirm(&conn, old).unwrap();
    retirements::renamed(&conn, &[(old.into(), "unit:alias".into())]).unwrap();
    let confirmed = read();
    assert!(confirmed.names.contains("unit:alias"));
    assert!(confirmed.signatures.contains("source:identity"));
    assert_eq!(confirmed.signatures.len(), 1);
    let first = retirements::page(&conn, "unit", "", 1).unwrap();
    assert_eq!(first.next.as_deref(), Some("unit:alias"));
    assert!(
        retirements::page(&conn, "unit", "unit:alias", 1)
            .unwrap()
            .names
            .contains(old)
    );
    policy.family_shares = false;
    hub::candidate_round::publish(&conn, &policy).unwrap();
    assert!(read().names.is_empty());
}

#[test]
fn a_direct_retirement_also_protects_a_unique_identity() {
    use hub::retirements::{self, Retirement};
    let conn = hub::open_in_memory().unwrap();
    enabled_weekly(&conn);
    let now = start().now();
    hub::listings::put(
        &conn,
        "unit",
        "hash",
        r#"{"checks":[{"check":"unit:old","location":"identity"}]}"#,
        "machine",
        &now.to_string(),
    )
    .unwrap();
    retirements::record(
        &conn,
        &Retirement {
            check: "unit:old",
            ticket: "AB123",
            commit: "abcd",
            actor: "operator",
            machine: "host",
            note: "Verified absent",
            evidence: "verified-tip",
            at: now,
        },
    )
    .unwrap();
    let page = retirements::page(&conn, "unit", "", 20).unwrap();
    assert!(page.names.contains("unit:old"));
    assert!(page.signatures.contains("source:identity"));
}

#[test]
fn a_closed_batch_waits_for_a_new_authoritative_tip_and_accepts_a_return() {
    use ignite_core::protocol::hub::{TipState, TipVerified};
    let mut conn = hub::open_in_memory().unwrap();
    let now = start().now();
    enabled_weekly(&conn);
    for check in ["unit:deleted", "unit:returned"] {
        list_check(&mut conn, check);
        add_close(&conn, 1, check, now);
        add_close(&conn, 2, check, now);
    }
    let batch = invalid_checks::review(&mut conn, &Rules::default(), now).unwrap();
    let ticket = &batch.filed[0].ticket;
    assert!(hub::retirements::pending_batch(&conn).unwrap().is_empty());
    conn.execute(
        "UPDATE tickets SET status='closed',closed_at=?2,landed=?3 WHERE id=?1",
        params![ticket, now.to_string(), r#"{"commits":["beef"]}"#],
    )
    .unwrap();
    let mut verified = TipVerified {
        commit: "aaaa".parse().unwrap(),
        machine: "host".parse().unwrap(),
        state: TipState::Verified,
        regression_passes: None,
        regression_absences: Some(vec![
            "unit:deleted".parse().unwrap(),
            "unit:returned".parse().unwrap(),
        ]),
        regression_listed: Some(vec!["unit:returned".parse().unwrap()]),
        failure: None,
        failed_descendant: None,
    };
    for (time, sha) in [(-1., "aaaa"), (10., "bbbb")] {
        conn.execute(
            "INSERT INTO tips(commit_sha,seen,state) VALUES(?1,?2,'verified')",
            params![sha, now.plus_seconds(time).to_string()],
        )
        .unwrap();
    }
    super::regressions::confirm_by_tip(&mut conn, &verified, now).unwrap();
    assert_eq!(hub::retirements::pending_batch(&conn).unwrap().len(), 2);
    verified.commit = "bbbb".parse().unwrap();
    verified.failed_descendant = Some("cccc".parse().unwrap());
    super::regressions::confirm_by_tip(&mut conn, &verified, now).unwrap();
    assert_eq!(hub::retirements::pending_batch(&conn).unwrap().len(), 2);
    verified.failed_descendant = None;
    super::regressions::confirm_by_tip(&mut conn, &verified, now).unwrap();
    assert!(hub::retirements::pending_batch(&conn).unwrap().is_empty());
    let ledger = hub::retirements::page(&conn, "unit", "", 10).unwrap();
    assert!(ledger.names.contains("unit:deleted"));
    assert!(!ledger.names.contains("unit:returned"));
}
