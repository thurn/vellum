use rusqlite::Connection;

use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::hub::{
    FoundBy, LandingAttribution, LandingRegression, RegressionAttribution, RegressionReport,
    Suspect,
};
use ignite_core::protocol::tickets::{EdgeKind, TicketType, regression_culprit};
use ignite_core::time::Timestamp;
use ignite_core::tipround::CulpritSearch;
use ignite_core::traits::Clock;
use ignite_store::hub::{self, edges, tickets, tips};

use super::abandon;
use crate::upkeep::filing::UPKEEP;
use crate::upkeep::regressions::landing::{file, finish, next};
use crate::upkeep::tests::{apply, create, start};

fn baseline(check: &str, tip: &str) -> LandingRegression {
    let tip: Commit = tip.parse().unwrap();
    LandingRegression {
        report: RegressionReport {
            check: check.parse().unwrap(),
            first_bad: tip.clone(),
            last_good: "0000".parse().unwrap(),
            caused_by: None,
            output: "failed".to_owned(),
            suspects: Vec::new(),
            platform: None,
            search: None,
            found_by: FoundBy::Landing,
            detected_at: Some(tip),
        },
        inputs: vec!["inputs.txt".to_owned()],
        input_hash: None,
    }
}

fn culprit_ticket(conn: &mut Connection, now: Timestamp) -> TicketId {
    let id = apply(
        conn,
        vec![create("Reorder payers", TicketType::Task, None, &[])],
        now,
    )
    .remove(0);
    TicketId::new(&id).unwrap()
}

/// Reports that `pending`'s search blamed the landing of `culprit`, which ends at `commit`.
fn name(
    conn: &mut Connection,
    pending: LandingAttribution,
    culprit: &TicketId,
    commit: &str,
    now: Timestamp,
) {
    let mut report = pending.baseline.report;
    report.first_bad = commit.parse().unwrap();
    report.search = Some(CulpritSearch::Bisected { runs: 2 });
    report.caused_by = Some(culprit.clone());
    let result = RegressionAttribution {
        ticket: pending.ticket,
        report,
        assignment: pending.assignment,
    };
    finish(conn, UPKEEP, &result, now).unwrap();
}

fn culprit_of(conn: &Connection, ticket: &str) -> Option<TicketId> {
    regression_culprit(&tickets::load(conn, ticket).unwrap().unwrap())
}

fn comments(conn: &Connection, ticket: &str) -> Vec<String> {
    tickets::comments(conn, ticket)
        .unwrap()
        .into_iter()
        .map(|comment| comment.text)
        .collect()
}

#[test]
fn a_second_regression_tests_the_named_landing_and_is_linked() {
    let now = start().now();
    let mut conn = hub::open_in_memory().unwrap();
    let culprit = culprit_ticket(&mut conn, now);
    let one = file(&mut conn, UPKEEP, &baseline("demo:one", "1111"), now).unwrap();
    let two = file(&mut conn, UPKEEP, &baseline("demo:two", "2222"), now).unwrap();
    assert_ne!(one, two);

    let first = next(&conn, UPKEEP.machine, now).unwrap().unwrap();
    assert_eq!(first.suspect, None);
    name(&mut conn, first, &culprit, "abcd", now);
    let second = next(&conn, UPKEEP.machine, now).unwrap().unwrap();
    assert_eq!(
        second.suspect,
        Some(Suspect {
            commit: "abcd".parse().unwrap(),
            only: false
        })
    );
    name(&mut conn, second, &culprit, "abcd", now);

    assert_eq!(culprit_of(&conn, &one), Some(culprit.clone()));
    assert_eq!(culprit_of(&conn, &two), Some(culprit));
    assert_eq!(
        edges::kind(&conn, &two, &one).unwrap(),
        Some(EdgeKind::Related)
    );
}

#[test]
fn a_check_that_failed_before_the_named_landing_is_not_linked() {
    let now = start().now();
    let mut conn = hub::open_in_memory().unwrap();
    let culprit = culprit_ticket(&mut conn, now);
    let older = culprit_ticket(&mut conn, now);
    let one = file(&mut conn, UPKEEP, &baseline("demo:one", "1111"), now).unwrap();
    let two = file(&mut conn, UPKEEP, &baseline("demo:two", "2222"), now).unwrap();

    let first = next(&conn, UPKEEP.machine, now).unwrap().unwrap();
    name(&mut conn, first, &culprit, "abcd", now);
    // The check fails at the parent of `abcd`, so the search goes on to an older landing.
    let second = next(&conn, UPKEEP.machine, now).unwrap().unwrap();
    name(&mut conn, second, &older, "9999", now);

    assert_eq!(culprit_of(&conn, &two), Some(older));
    assert_eq!(edges::kind(&conn, &two, &one).unwrap(), None);
}

#[test]
fn a_search_outlives_its_fixed_check_while_it_can_still_help() {
    let now = start().now();
    let mut conn = hub::open_in_memory().unwrap();
    let id = file(&mut conn, UPKEEP, &baseline("demo:one", "1111"), now).unwrap();
    let same = file(&mut conn, UPKEEP, &baseline("demo:two", "1111"), now).unwrap();
    assert_eq!(id, same);

    tips::regression_fixed(&conn, "demo:one").unwrap();
    abandon(&mut conn, now).unwrap();
    let pending = next(&conn, UPKEEP.machine, now).unwrap().unwrap();
    assert_eq!(pending.baseline.report.check.as_str(), "demo:one");

    // Once nothing on the ticket fails, both searches end, and the ticket says so.
    tips::regression_fixed(&conn, "demo:two").unwrap();
    abandon(&mut conn, now).unwrap();
    assert_eq!(next(&conn, UPKEEP.machine, now).unwrap(), None);
    let notes: Vec<String> = comments(&conn, &id)
        .into_iter()
        .filter(|text| text.contains("ended without an answer"))
        .collect();
    assert_eq!(notes.len(), 2, "{notes:?}");
}

#[test]
fn a_regression_with_no_queued_search_only_tests_the_named_landing() {
    let now = start().now();
    let mut conn = hub::open_in_memory().unwrap();
    let culprit = culprit_ticket(&mut conn, now);
    file(&mut conn, UPKEEP, &baseline("demo:one", "1111"), now).unwrap();
    let mut unsearched = baseline("demo:two", "2222").report;
    unsearched.found_by = FoundBy::TipVerification;
    let (two, _) = crate::upkeep::regressions::file(&mut conn, UPKEEP, &unsearched, now).unwrap();

    let first = next(&conn, UPKEEP.machine, now).unwrap().unwrap();
    name(&mut conn, first, &culprit, "abcd", now);
    let second = next(&conn, UPKEEP.machine, now).unwrap().unwrap();
    assert!(second.suspect.as_ref().unwrap().only);

    // Its range lacks the landing, so there is nothing to say.
    let before = comments(&conn, &two).len();
    let result = RegressionAttribution {
        ticket: second.ticket,
        report: second.baseline.report,
        assignment: second.assignment,
    };
    finish(&mut conn, UPKEEP, &result, now).unwrap();
    assert_eq!(comments(&conn, &two).len(), before);
    assert_eq!(next(&conn, UPKEEP.machine, now).unwrap(), None);
}

/// A repair gets the reservation labels that its culprit inherits, whether the culprit is
/// known when the regression is filed or a later search finds it.
#[test]
fn a_regression_gets_its_culprits_reservation_label() {
    for found_later in [false, true] {
        let now = start().now();
        let mut conn = hub::open_in_memory().unwrap();
        let mut settings = hub::fleet_settings::settings(&conn).unwrap();
        settings.reserve("claude", "sprint:proven");
        hub::fleet_settings::put(&mut conn, settings.version, settings, "operator", now).unwrap();
        let epic = apply(
            &mut conn,
            vec![create("Sprint", TicketType::Epic, None, &[])],
            now,
        )
        .remove(0);
        let culprit = apply(
            &mut conn,
            vec![create("Payers", TicketType::Task, Some(&epic), &[])],
            now,
        )
        .remove(0);
        conn.execute(
            "UPDATE tickets SET labels = '[\"sprint:proven\"]' WHERE id = ?1",
            [&epic],
        )
        .unwrap();
        let culprit = TicketId::new(&culprit).unwrap();

        let id = if found_later {
            let id = file(&mut conn, UPKEEP, &baseline("demo:check", "1111"), now).unwrap();
            let pending = next(&conn, UPKEEP.machine, now).unwrap().unwrap();
            name(&mut conn, pending, &culprit, "1111", now);
            id
        } else {
            let mut report = baseline("demo:check", "1111").report;
            report.caused_by = Some(culprit);
            crate::upkeep::regressions::file(&mut conn, UPKEEP, &report, now)
                .unwrap()
                .0
        };

        let labels = tickets::load(&conn, &id).unwrap().unwrap().labels;
        assert!(labels.contains(&"sprint:proven".to_owned()), "{labels:?}");
    }
}
