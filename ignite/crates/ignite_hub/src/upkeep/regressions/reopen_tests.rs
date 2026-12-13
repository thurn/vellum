//! A tip round that sees a check fail again after its regression ticket closed reopens that
//! ticket as soon as it reports the failure, before any culprit search. The search's later
//! result only adds the culprit to the reopened ticket.

use ignite_core::ids::TicketId;
use ignite_core::protocol::hub::{
    FoundBy, LandingRegression, RegressionAttribution, RegressionReport,
};
use ignite_core::protocol::tickets::{Operation, Status, TicketType, regression_culprit};
use ignite_core::tipround::CulpritSearch;
use ignite_core::traits::Clock;
use ignite_store::hub::{self, tickets};

use super::{Outcome, file, landing};
use crate::upkeep::filing::UPKEEP;
use crate::upkeep::tests::{apply, create, start};

fn failed_at(tip: &str) -> RegressionReport {
    RegressionReport {
        check: "client:late-game".parse().unwrap(),
        first_bad: tip.parse().unwrap(),
        last_good: "0000".parse().unwrap(),
        caused_by: None,
        output: format!("failed at {tip}"),
        suspects: Vec::new(),
        platform: None,
        search: None,
        found_by: FoundBy::TipVerification,
        detected_at: Some(tip.parse().unwrap()),
    }
}

fn texts(conn: &rusqlite::Connection, id: &str) -> Vec<String> {
    tickets::comments(conn, id)
        .unwrap()
        .into_iter()
        .map(|comment| comment.text)
        .collect()
}

#[test]
fn a_failure_reported_before_its_search_reopens_the_closed_ticket() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let culprit = apply(
        &mut conn,
        vec![create("Seeded fixtures", TicketType::Task, None, &[])],
        clock.now(),
    )
    .remove(0);
    let (id, outcome) = file(&mut conn, UPKEEP, &failed_at("1111"), clock.now()).unwrap();
    assert_eq!(outcome, Outcome::Created);
    clock.advance(600.0);
    let close = Operation::Close {
        id: id.clone(),
        reason: "fixed".to_owned(),
        include_ready: false,
    };
    apply(&mut conn, vec![close], clock.now());

    // Two days later a held round sees the check fail again, and files it as soon as its
    // family finishes, leaving the search to the pool.
    clock.advance(2.0 * 86_400.0);
    let mut early = failed_at("2222");
    early.search = Some(CulpritSearch::NotRun {
        why: "master was held back".to_owned(),
    });
    let failure = LandingRegression {
        report: early,
        inputs: vec!["src/fixture.rs".to_owned()],
        input_hash: None,
    };
    let reopened = landing::file_handoff(&mut conn, UPKEEP, &failure, clock.now()).unwrap();

    assert_eq!(reopened, id);
    let ticket = tickets::load(&conn, &id).unwrap().unwrap();
    assert_eq!(ticket.status, Status::Open);
    assert_eq!(regression_culprit(&ticket), None);
    let comments = texts(&conn, &id);
    assert_eq!(comments.len(), 1, "{comments:?}");
    assert!(comments[0].contains("still fails"), "{comments:?}");

    // The search finds the culprit and only adds it.
    clock.advance(35.0 * 60.0);
    let pending = landing::next(&conn, UPKEEP.machine, clock.now())
        .unwrap()
        .expect("the reopen queued a culprit search");
    let mut report = pending.baseline.report.clone();
    report.search = Some(CulpritSearch::OneCandidate);
    report.caused_by = Some(TicketId::new(&culprit).unwrap());
    let result = RegressionAttribution {
        ticket: pending.ticket,
        report,
        assignment: pending.assignment,
    };
    landing::finish(&mut conn, UPKEEP, &result, clock.now()).unwrap();

    let ticket = tickets::load(&conn, &id).unwrap().unwrap();
    assert_eq!(ticket.status, Status::Open);
    assert_eq!(
        regression_culprit(&ticket).map(|culprit| culprit.to_string()),
        Some(culprit)
    );
    let comments = texts(&conn, &id);
    assert_eq!(comments.len(), 2, "{comments:?}");
    assert!(
        comments[1].starts_with("The culprit search for client:late-game finished."),
        "{comments:?}"
    );
}
