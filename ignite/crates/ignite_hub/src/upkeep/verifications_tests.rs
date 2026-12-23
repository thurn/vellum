//! Upkeep keeps an unclaimed request to verify a staging failure at the tip while its landing is
//! open, and files the repair of a failure the fleet confirmed under a request.

use std::collections::BTreeMap;

use rusqlite::{Connection, params};
use serde_json::json;

use ignite_core::fakes::FakeClock;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{NewResult, ResultCost, ResultKey};
use ignite_core::protocol::tickets::{Operation, Status, Ticket, TicketFields, TicketType};
use ignite_core::time::Timestamp;
use ignite_core::traits::Clock;
use ignite_store::hub::{self, results, tickets, tips};

use super::super::Upkeep;
use super::super::filing::{self, Filing, UPKEEP};
use super::super::signature::Signature;
use super::super::staging_landings_tests::{GitRepos, git};
use super::super::tests::{apply, create, ticket};
use crate::routes::checks::baseline::{Request, RequestedCheck, VERIFICATION_KEY};

fn key(check: &str, hash: char) -> ResultKey {
    ResultKey {
        check: check.parse().unwrap(),
        platform: None,
        hash: hash.to_string().repeat(64).parse().unwrap(),
    }
}

fn landing(conn: &mut Connection, now: Timestamp) -> String {
    apply(
        conn,
        vec![create("A cloud landing", TicketType::Task, None, &[])],
        now,
    )
    .remove(0)
}

/// Files a request, as the hub does for the cloud landing of `landing`, to verify `check` at
/// `baseline`.
fn request(
    conn: &mut Connection,
    landing: &str,
    check: &str,
    baseline: &str,
    now: Timestamp,
) -> String {
    let request = Request {
        baseline: baseline.parse().unwrap(),
        landing: landing.to_owned(),
        platform: None,
        checks: vec![RequestedCheck {
            key: key(check, 'a'),
            candidate_hash: "c".repeat(64).parse().unwrap(),
            hashed_at: None,
            repair: None,
        }],
    };
    let filing = Filing {
        evidence: baseline.to_owned(),
        signature: Signature {
            subject: landing.to_owned(),
            category: "baseline-verification".to_owned(),
            platform: String::new(),
            diagnostic: baseline.to_owned(),
        },
        fields: TicketFields {
            title: Some(format!("Verify staging failure of {check}")),
            metadata: Some(BTreeMap::from([(
                VERIFICATION_KEY.to_owned(),
                json!(request),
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

fn close(conn: &mut Connection, id: &str, now: Timestamp) {
    let close = Operation::Close {
        id: id.to_owned(),
        reason: "Done.".to_owned(),
        include_ready: false,
    };
    apply(conn, vec![close], now);
}

fn claim(conn: &Connection, id: &str) {
    conn.execute(
        "UPDATE tickets SET status = 'in_progress', assignee = 'cli-a' WHERE id = ?1",
        params![id],
    )
    .unwrap();
}

/// Records a fleet run of `key` at `commit` under the request `id`.
fn run(
    conn: &mut Connection,
    id: &str,
    key: ResultKey,
    commit: &str,
    outcome: Outcome,
    now: Timestamp,
) {
    conn.execute(
        "INSERT INTO records (machine, ticket, verb, class, family, queued_s, wall_s,
                              cpu_s, peak_mb, commit_sha, ignite, at)
         VALUES ('m-1', ?1, 'test', 'agent', 'unit', 0, 0, 0, 0, ?2, 'v', ?3)",
        params![id, commit, now.to_string()],
    )
    .unwrap();
    let record = ignite_core::ids::RecordId(conn.last_insert_rowid().try_into().unwrap());
    let result = NewResult {
        key,
        outcome,
        machine: "m-1".parse().unwrap(),
        record,
        output: None,
        tail: None,
        cost: ResultCost::default(),
        areas: Vec::new(),
        stage: None,
    };
    results::store(conn, &[result], now).unwrap();
}

fn stored(ticket: &Ticket) -> Request {
    Request::of(ticket).expect("a verification request")
}

#[test]
fn an_unclaimed_request_follows_the_tip_until_its_landing_closes() {
    let repos = GitRepos::new("following");
    let clock = FakeClock::new(Timestamp::EPOCH);
    let mut conn = hub::open_in_memory().unwrap();
    let baseline = git(&repos.worker_checkout, &["rev-parse", "HEAD"]);
    let landings = [
        landing(&mut conn, clock.now()),
        landing(&mut conn, clock.now()),
    ];
    let waiting = request(
        &mut conn,
        &landings[0],
        "unit:waiting",
        &baseline,
        clock.now(),
    );
    let claimed = request(
        &mut conn,
        &landings[1],
        "unit:claimed",
        &baseline,
        clock.now(),
    );
    claim(&conn, &claimed);
    let mut upkeep = Upkeep::new(None).unwrap().with_staging(repos.staging());

    let version = ticket(&conn, &waiting).version;
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(ticket(&conn, &waiting).version, version);

    let tip = repos.push_commit("src/lib.rs", "feat: advance staging");
    clock.advance(60.0);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    let moved = ticket(&conn, &waiting);
    assert_eq!(moved.status, Status::Open);
    assert_eq!(stored(&moved).baseline, tip);
    // The listed hashes are still those of the old commit, and the body says so.
    assert!(moved.body.contains(tip.as_str()), "{}", moved.body);
    assert!(
        moved.body.contains(&format!("(computed at {baseline})"))
            && moved.body.contains("Your run records the new ones."),
        "{}",
        moved.body
    );
    assert_eq!(stored(&ticket(&conn, &claimed)).baseline.as_str(), baseline);

    for id in &landings {
        close(&mut conn, id, clock.now());
    }
    clock.advance(60.0);
    let report = upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(report.tickets_closed, vec![waiting.clone()]);
    assert_eq!(ticket(&conn, &waiting).status, Status::Closed);
    assert_eq!(ticket(&conn, &claimed).status, Status::InProgress);
}

#[test]
fn a_failure_recorded_under_a_request_files_its_repair_once() {
    let repos = GitRepos::new("confirming");
    let clock = FakeClock::new(Timestamp::EPOCH);
    let mut conn = hub::open_in_memory().unwrap();
    let baseline = git(&repos.worker_checkout, &["rev-parse", "HEAD"]);
    let mut requests = Vec::new();
    for check in ["unit:fails", "unit:passes", "unit:elsewhere"] {
        let landing = landing(&mut conn, clock.now());
        let id = request(&mut conn, &landing, check, &baseline, clock.now());
        claim(&conn, &id);
        requests.push(id);
    }
    // The worker ran at a newer tip, where the check has another input hash.
    let tip = repos.push_commit("src/lib.rs", "feat: advance staging");
    let unknown = "e".repeat(40);
    for (id, check, commit, outcome) in [
        (&requests[0], "unit:fails", tip.as_str(), Outcome::Fail),
        (&requests[1], "unit:passes", tip.as_str(), Outcome::Pass),
        (&requests[2], "unit:elsewhere", &unknown, Outcome::Fail),
    ] {
        run(&mut conn, id, key(check, 'b'), commit, outcome, clock.now());
    }
    close(&mut conn, &requests[0], clock.now());

    let mut upkeep = Upkeep::new(None).unwrap().with_staging(repos.staging());
    clock.advance(60.0);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    let open = tips::open_regressions(&conn).unwrap();
    assert_eq!(open.len(), 1, "{open:?}");
    assert_eq!(open[0].0, "unit:fails");
    let request = tickets::load(&conn, &requests[0]).unwrap().unwrap();
    assert_eq!(request.status, Status::Closed);
    let repair = stored(&request).checks[0].repair.clone();
    assert_eq!(repair.map(|id| id.to_string()), Some(open[0].1.clone()));

    // Once the repair is closed, the old run files nothing more.
    close(&mut conn, &open[0].1, clock.now());
    clock.advance(60.0);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(ticket(&conn, &open[0].1).status, Status::Closed);
}
