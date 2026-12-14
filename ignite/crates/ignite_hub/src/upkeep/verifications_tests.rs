//! Upkeep closes a request to verify a staging failure once `staging` has moved past its commit,
//! unless a worker has claimed it.

use std::collections::BTreeMap;

use rusqlite::{Connection, params};
use serde_json::json;

use ignite_core::fakes::FakeClock;
use ignite_core::protocol::tickets::{Status, TicketFields};
use ignite_core::time::Timestamp;
use ignite_core::traits::Clock;
use ignite_store::hub::{self, tickets};

use super::super::Upkeep;
use super::super::filing::{self, Filing, UPKEEP};
use super::super::signature::Signature;
use super::super::staging_landings_tests::{GitRepos, git};
use crate::routes::checks::baseline::VERIFICATION_KEY;

/// Files a request, as the hub does for a cloud landing, to verify `check` at `baseline`.
fn request(conn: &mut Connection, check: &str, baseline: &str, now: Timestamp) -> String {
    let signature = Signature {
        subject: check.to_owned(),
        category: "baseline-verification".to_owned(),
        platform: String::new(),
        diagnostic: baseline.to_owned(),
    };
    let filing = Filing {
        evidence: baseline.to_owned(),
        signature,
        fields: TicketFields {
            title: Some(format!("Verify staging failure of {check}")),
            metadata: Some(BTreeMap::from([(
                VERIFICATION_KEY.to_owned(),
                json!({"baseline": baseline}),
            )])),
            ..TicketFields::default()
        },
        deps: Vec::new(),
        released: true,
        person: false,
        any_machine: false,
    };
    filing::file(conn, UPKEEP, &filing, now).unwrap().ticket
}

fn status(conn: &Connection, id: &str) -> Status {
    tickets::load(conn, id).unwrap().unwrap().status
}

#[test]
fn an_unclaimed_request_closes_when_staging_moves_past_its_commit() {
    let repos = GitRepos::new("superseded");
    let clock = FakeClock::new(Timestamp::EPOCH);
    let mut conn = hub::open_in_memory().unwrap();
    let baseline = git(&repos.worker_checkout, &["rev-parse", "HEAD"]);
    let waiting = request(&mut conn, "unit:waiting", &baseline, clock.now());
    let claimed = request(&mut conn, "unit:claimed", &baseline, clock.now());
    conn.execute(
        "UPDATE tickets SET status = 'in_progress', assignee = 'cli-a' WHERE id = ?1",
        params![claimed],
    )
    .unwrap();
    let mut upkeep = Upkeep::new(None).unwrap().with_staging(repos.staging());

    let report = upkeep.pass(&mut conn, clock.now()).unwrap();
    assert!(!report.tickets_closed.contains(&waiting), "{report:?}");
    assert_eq!(status(&conn, &waiting), Status::Open);

    let tip = repos.push_commit("src/lib.rs", "feat: advance staging");
    clock.advance(60.0);
    let report = upkeep.pass(&mut conn, clock.now()).unwrap();
    assert!(report.tickets_closed.contains(&waiting), "{report:?}");
    let closed = tickets::load(&conn, &waiting).unwrap().unwrap();
    assert_eq!(closed.status, Status::Closed);
    let reason = closed.close_reason.unwrap_or_default();
    assert!(
        reason.starts_with("Superseded") && reason.contains(tip.as_str()),
        "{reason}"
    );
    assert_eq!(status(&conn, &claimed), Status::InProgress);
}
