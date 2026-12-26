//! Repair tickets for the failures a scheduled native sweep reports.

use super::*;
use crate::auth::Writer;
use crate::routes::{self, tip_rounds};
use crate::upkeep::tests::{all_tickets, ticket};
use ignite_core::protocol::hub::{OpenRegressions, ResultKey};
use ignite_core::protocol::tickets::Status;
use ignite_core::tipround::native::{Coverage, Failure, Request, Schedule};
use ignite_store::hub::tip_coverage::native::{apply, repairs};

fn setup() -> Connection {
    let conn = hub::open_in_memory().unwrap();
    machine(&conn, "m-1", Os::Macos);
    let schedule = Schedule {
        family: "frames".into(),
        platform: Os::Macos,
        host: Some("m-1".into()),
        hours: 6,
        cloud: false,
        reserved: false,
        cpu_minutes: None,
    };
    conn.execute(
        "INSERT INTO native_coverage VALUES('frames','macos',1,?1)",
        [serde_json::to_string(&Coverage::new(schedule, at(0))).unwrap()],
    )
    .unwrap();
    conn
}

/// Makes the sweep due at `minute`, since a run in which every check had a result ends until its
/// next start time.
fn due_now(conn: &Connection, minute: u32) {
    let at = at(minute).to_string();
    conn.execute(
        "UPDATE native_coverage SET snapshot=json_set(snapshot,'$.due',?1,'$.next_try',?1)",
        [at],
    )
    .unwrap();
}

fn report(conn: &mut Connection, master: &str, minute: u32, outcome: Option<bool>) -> Request {
    due_now(conn, minute);
    let job = apply(
        conn,
        &"m-1".parse().unwrap(),
        &Request::Claim {
            master: master.parse().unwrap(),
            yielding: None,
        },
        at(minute),
    )
    .unwrap()
    .job
    .unwrap();
    let key = ResultKey {
        check: "frames:table".parse().unwrap(),
        hash: "a".repeat(64).parse().unwrap(),
        platform: Some(Os::Macos),
    };
    let failure = (outcome == Some(false)).then_some(Failure {
        key,
        output: "table exceeded budget".into(),
    });
    Request::Report {
        family: job.schedule.family,
        platform: job.schedule.platform,
        target: job.target.unwrap(),
        attempt: job.attempt,
        passed: u32::from(outcome == Some(true)),
        found: 0,
        total: u32::from(outcome.is_some()),
        failed: failure.as_ref().map(|f| f.key.check.clone()),
        failures: failure.into_iter().collect(),
        incomplete: outcome.is_none().then(|| "transport unavailable".into()),
        blocked: None,
        missing_manifest: false,
        stopped: false,
        repaired: false,
        cursor: None,
        cpu_ms: 0,
        cleared: if outcome == Some(true) {
            job.retry
        } else {
            Vec::new()
        },
        finished: false,
    }
}

fn post(conn: &mut Connection, command: &Request, minute: u32) -> u16 {
    let req = routes::Request {
        method: "POST".into(),
        path: "/tips/native".into(),
        query: vec![],
        writer: Some(Writer {
            machine: "m-1".parse().unwrap(),
            actor: "daemon".into(),
        }),
        body: serde_json::to_vec(command).unwrap(),
        headers: vec![],
    };
    tip_rounds::handle(conn, &req, at(minute)).unwrap().status
}

fn regressions(conn: &mut Connection, gate: Option<&str>) -> OpenRegressions {
    let req = routes::Request {
        method: "GET".into(),
        path: "/regressions/open".into(),
        query: gate
            .into_iter()
            .map(|id| ("gate".into(), id.into()))
            .collect(),
        writer: None,
        body: vec![],
        headers: vec![],
    };
    let response = routes::checks::handle(conn, &req, at(1)).unwrap();
    serde_json::from_slice(&response.body).unwrap()
}

#[test]
fn only_an_accepted_verdict_owns_a_repair_until_the_sweep_passes() {
    let mut conn = setup();
    let stale = report(&mut conn, "aaaa", 0, Some(false));
    let lost = report(&mut conn, "bbbb", 31, None);
    assert_eq!(post(&mut conn, &stale, 31), 409);
    assert_eq!(post(&mut conn, &lost, 31), 200);
    assert!(repairs(&conn).unwrap().is_empty());
    assert!(all_tickets(&conn, at(31)).is_empty());
    let fail = report(&mut conn, "bbbb", 36, Some(false));
    assert_eq!(post(&mut conn, &fail, 36), 200);
    assert_eq!(post(&mut conn, &fail, 36), 409);
    let pending = repairs(&conn).unwrap();
    let id = pending[0].owner.as_ref().unwrap().as_str();
    let repair = ticket(&conn, id);
    assert_eq!(repair.status, Status::Open);
    assert_eq!(repair.needs_os, Some(Os::Macos));
    for text in [
        "frames:table",
        "aaaa",
        "macos",
        "table exceeded budget",
        "ignite test",
    ] {
        assert!(repair.body.contains(text), "{}", repair.body);
    }
    assert!(regressions(&mut conn, None).regressions.is_empty());
    assert!(
        regressions(&mut conn, Some("another"))
            .regressions
            .is_empty()
    );
    let own = regressions(&mut conn, Some(id));
    assert_eq!(own.regressions[0].check.as_str(), "frames:table");

    let retry = report(&mut conn, "aaaa", 41, Some(false));
    assert_eq!(post(&mut conn, &retry, 41), 200);
    let lost = report(&mut conn, "bbbb", 46, None);
    assert_eq!(post(&mut conn, &lost, 46), 200);
    record(&conn, "m-1", 46..=46, healthy());
    Upkeep::new(None).unwrap().pass(&mut conn, at(47)).unwrap();
    assert_eq!(repairs(&conn).unwrap(), pending);
    assert_eq!(all_tickets(&conn, at(47)).len(), 1);
    let pass = report(&mut conn, "cccc", 51, Some(true));
    assert_eq!(post(&mut conn, &pass, 51), 200);
    assert!(repairs(&conn).unwrap().is_empty());
    assert_eq!(ticket(&conn, id).status, Status::Closed);
}

#[test]
fn an_existing_regression_gets_one_comment_and_keeps_its_own_close_criteria() {
    let mut conn = setup();
    let id = create_ticket(
        &mut conn,
        TicketFields {
            title: Some("Repair the regression".into()),
            status: Some(Status::Open),
            ..TicketFields::default()
        },
        None,
    );
    conn.execute(
        "INSERT INTO regressions(check_name,ticket,first_bad,last_good,state,platform)
         VALUES ('frames:table',?1,'aaaa','0000','open','macos')",
        [id.as_str()],
    )
    .unwrap();
    for minute in [1, 6] {
        let fail = report(&mut conn, "aaaa", minute, Some(false));
        assert_eq!(post(&mut conn, &fail, minute), 200);
        assert_eq!(repairs(&conn).unwrap()[0].owner.as_ref(), Some(&id));
    }
    assert_eq!(tickets::comments(&conn, id.as_str()).unwrap().len(), 1);
    let pass = report(&mut conn, "bbbb", 11, Some(true));
    assert_eq!(post(&mut conn, &pass, 11), 200);
    assert_eq!(ticket(&conn, id.as_str()).status, Status::Open);
    assert_eq!(all_tickets(&conn, at(11)).len(), 1);
}

/// On cygnus, workers closed repair tickets for an oracle failure as already fixed on
/// `staging`, and upkeep reopened each within a minute because `master` was held back,
/// so the same tickets went to worker after worker.
#[test]
fn a_closed_repair_reopens_only_for_a_failure_at_another_master() {
    let mut conn = setup();
    let fail = report(&mut conn, "aaaa", 1, Some(false));
    assert_eq!(post(&mut conn, &fail, 1), 200);
    let owner = repairs(&conn).unwrap()[0].owner.clone().unwrap();
    crate::upkeep::tests::apply(
        &mut conn,
        vec![Operation::Close {
            id: owner.to_string(),
            reason: "already fixed on staging".into(),
            include_ready: false,
        }],
        at(2),
    );
    // A retry of the same master and an interrupted sweep bring no new evidence.
    let retry = report(&mut conn, "aaaa", 6, Some(false));
    assert_eq!(post(&mut conn, &retry, 6), 200);
    let lost = report(&mut conn, "bbbb", 11, None);
    assert_eq!(post(&mut conn, &lost, 11), 200);
    record(&conn, "m-1", 11..=11, healthy());
    Upkeep::new(None).unwrap().pass(&mut conn, at(12)).unwrap();
    assert_eq!(ticket(&conn, owner.as_str()).status, Status::Closed);
    // The repair keeps its owner, so a failure at a newer master reopens it.
    assert_eq!(repairs(&conn).unwrap()[0].owner.as_ref(), Some(&owner));
    let newer = report(&mut conn, "cccc", 16, Some(false));
    assert_eq!(post(&mut conn, &newer, 16), 200);
    assert_eq!(ticket(&conn, owner.as_str()).status, Status::Open);
    assert_eq!(all_tickets(&conn, at(16)).len(), 1);
}

fn landed(conn: &mut Connection, platform: &str) -> TicketId {
    let id = create_ticket(
        conn,
        TicketFields {
            title: Some("Fix the budget".into()),
            ..TicketFields::default()
        },
        None,
    );
    conn.execute(
        "INSERT INTO regressions(check_name,ticket,first_bad,last_good,state,platform)
         VALUES ('frames:table',?1,'aaaa','0000','fixed','macos')",
        [id.as_str()],
    )
    .unwrap();
    let work = serde_json::json!({"commits":["bbbb"],"files":[],"note":"repaired",
        "repair_passes":[{"check":"frames:table","platform":platform,"hash":"b".repeat(64)}]});
    conn.execute(
        "UPDATE tickets SET status='closed',landed=?2,landed_at=?3,closed_at=?3 WHERE id=?1",
        params![id.as_str(), work.to_string(), at(1).to_string()],
    )
    .unwrap();
    id
}

#[test]
fn a_verified_staging_repair_covers_an_old_pin_even_after_shipping() {
    let mut conn = setup();
    let id = landed(&mut conn, "macos");
    conn.execute(
        "INSERT INTO promoted_commits VALUES('aaaa','aaaa',?1,NULL)",
        [at(0).to_string()],
    )
    .unwrap();
    let first = report(&mut conn, "aaaa", 2, Some(false));
    // The hub stopped between accepting the evidence and filing.
    apply(&mut conn, &"m-1".parse().unwrap(), &first, at(2)).unwrap();
    Upkeep::new(None).unwrap().pass(&mut conn, at(3)).unwrap();
    let pending = repairs(&conn).unwrap();
    assert_eq!(pending[0].owner.as_ref(), Some(&id));
    assert_eq!(pending[0].fix.as_ref().unwrap().as_str(), "bbbb");
    let old = report(&mut conn, "aaaa", 7, Some(false));
    conn.execute(
        "INSERT INTO promoted_commits VALUES('bbbb','cccc',?1,NULL),('cccc','cccc',?1,NULL)",
        [at(8).to_string()],
    )
    .unwrap();
    assert_eq!(post(&mut conn, &old, 9), 200);
    assert_eq!(repairs(&conn).unwrap(), pending);
    assert_eq!(ticket(&conn, id.as_str()).status, Status::Closed);
    assert_eq!(all_tickets(&conn, at(9)).len(), 1);
    let current = report(&mut conn, "cccc", 14, Some(false));
    assert_eq!(post(&mut conn, &current, 14), 200);
    let row = repairs(&conn).unwrap().pop().unwrap();
    assert!(row.fix.is_none());
    assert_eq!(
        ticket(&conn, row.owner.unwrap().as_str()).status,
        Status::Open
    );
}

#[test]
fn a_pass_on_another_platform_cannot_cover_the_native_failure() {
    let mut conn = setup();
    let id = landed(&mut conn, "linux");
    let fail = report(&mut conn, "aaaa", 2, Some(false));
    assert_eq!(post(&mut conn, &fail, 2), 200);
    let row = repairs(&conn).unwrap().pop().unwrap();
    assert!(row.fix.is_none());
    assert_ne!(row.owner.unwrap(), id);
}

/// A failing report of `names` at `master`, each failing with one of five
/// outputs.
fn sweep(conn: &mut Connection, master: &str, minute: u32, names: &[String]) -> Request {
    let Request::Report {
        family,
        platform,
        target,
        attempt,
        ..
    } = report(conn, master, minute, Some(false))
    else {
        unreachable!("a report");
    };
    let failures: Vec<Failure> = names
        .iter()
        .enumerate()
        .map(|(i, name)| Failure {
            key: ResultKey {
                check: name.parse().unwrap(),
                hash: "a".repeat(64).parse().unwrap(),
                platform: Some(Os::Macos),
            },
            output: format!("variant {} diverged", i % 5),
        })
        .collect();
    let total = u32::try_from(failures.len()).unwrap() + 3;
    Request::Report {
        family,
        platform,
        target,
        attempt,
        passed: 3,
        found: 0,
        total,
        failed: Some(failures[0].key.check.clone()),
        failures,
        incomplete: None,
        blocked: None,
        missing_manifest: false,
        stopped: false,
        repaired: false,
        cursor: None,
        cpu_ms: 0,
        cleared: Vec::new(),
        finished: false,
    }
}

fn names(range: std::ops::Range<usize>) -> Vec<String> {
    range.map(|i| format!("frames:scenario-{i:02}")).collect()
}

fn checks_of(conn: &Connection, id: &str) -> Vec<String> {
    let meta = &ticket(conn, id).metadata[crate::upkeep::filing::CHECKS_KEY];
    serde_json::from_value(meta.clone()).unwrap()
}

fn gate(conn: &mut Connection, id: &str) -> Vec<String> {
    let mut checks: Vec<String> = regressions(conn, Some(id))
        .regressions
        .into_iter()
        .map(|r| r.check.to_string())
        .collect();
    checks.sort();
    checks
}

/// Marks the named rows passed, as a rotation's sweep of only those checks would.
fn pass(conn: &mut Connection, passed: &[String], minute: u32) {
    let mut rows = repairs(conn).unwrap();
    for row in &mut rows {
        if passed.contains(&row.failure.key.check.to_string()) {
            row.passed = Some("cccc".parse().unwrap());
        }
    }
    ignite_store::hub::tip_coverage::native::save_repairs(conn, &rows).unwrap();
    record(conn, "m-1", minute..=minute, healthy());
    Upkeep::new(None).unwrap().pass(conn, at(minute)).unwrap();
}

/// Uses all but `left` of the hourly allowance of automatic root tickets.
fn fill_allowance(conn: &mut Connection, left: usize, minute: u32) {
    use ignite_store::hub::batch::automatic::ROOTS_PER_HOUR;
    let ops = (0..ROOTS_PER_HOUR - left)
        .map(|i| crate::upkeep::tests::create(&format!("Finding {i}"), TicketType::Task, None, &[]))
        .collect();
    let mut tx = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .unwrap();
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops,
    };
    batch::apply_automatic_in(&mut tx, &request, "ignite-upkeep", "", at(minute)).unwrap();
    tx.commit().unwrap();
}

#[test]
fn one_sweep_of_many_failures_shares_one_owner_and_gate_until_every_check_passes() {
    let mut conn = setup();
    fill_allowance(&mut conn, 1, 0);
    let all = names(0..37);
    let fail = sweep(&mut conn, "aaaa", 1, &all);
    assert_eq!(post(&mut conn, &fail, 1), 200);
    let rows = repairs(&conn).unwrap();
    assert_eq!(rows.len(), 37);
    let owner = rows[0].owner.clone().unwrap();
    assert!(rows.iter().all(|r| r.owner.as_ref() == Some(&owner)));
    let id = owner.as_str();
    let repair = ticket(&conn, id);
    assert_eq!(repair.title, "Repair 37 frames checks on macos");
    assert!(repair.labels.contains(&"tier:light".into()));
    assert_eq!(checks_of(&conn, id), all);
    for name in &all {
        assert!(
            repair.body.contains(&format!("- `{name}`")),
            "{}",
            repair.body
        );
    }
    // One run per check would start the engines 37 times.
    assert!(
        repair
            .body
            .contains("`ignite test <check> <check>... --rerun`")
            && repair.body.contains("in that one command"),
        "{}",
        repair.body
    );
    // Five distinct outputs: three are quoted, and the body says two are left out.
    assert_eq!(
        repair.body.matches("diverged").count(),
        3,
        "{}",
        repair.body
    );
    assert!(repair.body.contains("2 other outputs are left out"));
    assert_eq!(gate(&mut conn, id), all);
    assert!(regressions(&mut conn, None).regressions.is_empty());

    // A retry at the same master keeps the owner, and a new name joins it.
    let more = names(0..38);
    let retry = sweep(&mut conn, "aaaa", 6, &more);
    assert_eq!(post(&mut conn, &retry, 6), 200);
    let rows = repairs(&conn).unwrap();
    assert_eq!(rows.len(), 38);
    assert!(rows.iter().all(|r| r.owner.as_ref() == Some(&owner)));
    assert_eq!(checks_of(&conn, id), more);
    assert_eq!(ticket(&conn, id).title, "Repair 38 frames checks on macos");
    assert_eq!(gate(&mut conn, id), more);
    let filed = all_tickets(&conn, at(6));
    assert_eq!(
        filed
            .iter()
            .filter(|t| t.labels.contains(&"native-repair".into()))
            .count(),
        1
    );

    // A pass of some checks leaves the rest in the gate and the ticket open.
    pass(&mut conn, &more[..20], 11);
    assert_eq!(ticket(&conn, id).status, Status::Open);
    assert_eq!(gate(&mut conn, id), more[20..]);
    assert_eq!(repairs(&conn).unwrap().len(), 18);
    pass(&mut conn, &more[20..], 16);
    assert_eq!(ticket(&conn, id).status, Status::Closed);
    assert!(repairs(&conn).unwrap().is_empty());
}

#[test]
fn a_close_proving_one_check_reopens_the_owner_for_the_rest() {
    let mut conn = setup();
    let all = names(0..4);
    let fail = sweep(&mut conn, "aaaa", 1, &all);
    assert_eq!(post(&mut conn, &fail, 1), 200);
    let owner = repairs(&conn).unwrap()[0].owner.clone().unwrap();
    let id = owner.as_str();
    let work = serde_json::json!({"commits":["bbbb"],"files":[],"note":"repaired",
        "repair_passes":[{"check":all[0],"platform":"macos","hash":"b".repeat(64)}]});
    conn.execute(
        "UPDATE tickets SET status='closed',landed=?2,landed_at=?3,closed_at=?3 WHERE id=?1",
        params![id, work.to_string(), at(2).to_string()],
    )
    .unwrap();
    record(&conn, "m-1", 3..=3, healthy());
    Upkeep::new(None).unwrap().pass(&mut conn, at(3)).unwrap();
    let rows = repairs(&conn).unwrap();
    let proven = rows.iter().find(|r| r.failure.key.check.as_str() == all[0]);
    assert_eq!(proven.unwrap().fix.as_ref().unwrap().as_str(), "bbbb");
    assert!(rows.iter().all(|r| r.owner.as_ref() == Some(&owner)));
    assert_eq!(ticket(&conn, id).status, Status::Open);
    assert_eq!(all_tickets(&conn, at(3)).len(), 1);
    assert_eq!(gate(&mut conn, id), all[1..]);
}

/// The ticket keeps its first landing when it reopens. A later worker who finds
/// nothing left to land closes it, and that close holds for the same master.
#[test]
fn an_unlanded_close_holds_after_an_earlier_claim_landed() {
    let mut conn = setup();
    let all = names(0..2);
    let fail = sweep(&mut conn, "aaaa", 1, &all);
    assert_eq!(post(&mut conn, &fail, 1), 200);
    let owner = repairs(&conn).unwrap()[0].owner.clone().unwrap();
    let id = owner.as_str();
    let work = serde_json::json!({"commits":["bbbb"],"files":[],"note":"repaired",
        "repair_passes":[]});
    conn.execute(
        "UPDATE tickets SET status='closed',landed=?2,claimed_at=?3,landed_at=?4,closed_at=?4
         WHERE id=?1",
        params![id, work.to_string(), at(2).to_string(), at(3).to_string()],
    )
    .unwrap();
    record(&conn, "m-1", 4..=4, healthy());
    Upkeep::new(None).unwrap().pass(&mut conn, at(4)).unwrap();
    let reopened = ticket(&conn, id);
    assert_eq!(reopened.status, Status::Open);
    assert!(reopened.landed_at.is_some());

    conn.execute(
        "UPDATE tickets SET status='closed',claimed_at=?2,closed_at=?3 WHERE id=?1",
        params![id, at(5).to_string(), at(6).to_string()],
    )
    .unwrap();
    let retry = sweep(&mut conn, "aaaa", 7, &all);
    assert_eq!(post(&mut conn, &retry, 7), 200);
    assert_eq!(ticket(&conn, id).status, Status::Closed);
    let later = sweep(&mut conn, "cccc", 13, &all);
    assert_eq!(post(&mut conn, &later, 13), 200);
    assert_eq!(ticket(&conn, id).status, Status::Open);
}

#[test]
fn other_platforms_families_and_masters_get_owners_of_their_own() {
    use ignite_store::hub::tip_coverage::native::{Repair, save_repairs};
    let mut conn = setup();
    let row = |check: &str, platform: Os, target: &str| Repair {
        platform,
        target: target.parse().unwrap(),
        failure: Failure {
            key: ResultKey {
                check: check.parse().unwrap(),
                hash: "a".repeat(64).parse().unwrap(),
                platform: Some(platform),
            },
            output: "diverged".into(),
        },
        owner: None,
        fix: None,
        passed: None,
        open_for: None,
    };
    save_repairs(
        &conn,
        &[
            row("frames:a", Os::Macos, "aaaa"),
            row("frames:b", Os::Macos, "aaaa"),
            row("frames:a", Os::Linux, "aaaa"),
            row("sound:a", Os::Macos, "aaaa"),
            row("sound:b", Os::Macos, "aaaa"),
            row("frames:c", Os::Macos, "bbbb"),
        ],
    )
    .unwrap();
    record(&conn, "m-1", 1..=1, healthy());
    Upkeep::new(None).unwrap().pass(&mut conn, at(1)).unwrap();
    let owners: Vec<TicketId> = repairs(&conn)
        .unwrap()
        .into_iter()
        .map(|r| r.owner.unwrap())
        .collect();
    assert_eq!(owners[0], owners[1]);
    assert_eq!(owners[3], owners[4]);
    let distinct: std::collections::BTreeSet<_> = owners.iter().collect();
    assert_eq!(distinct.len(), 4);
    assert_eq!(ticket(&conn, owners[2].as_str()).needs_os, Some(Os::Linux));
    assert_eq!(checks_of(&conn, owners[3].as_str()), ["sound:a", "sound:b"]);
}

/// A worker who closes a sweep's shared ticket without landing has judged the
/// failures it listed. A retry of the same master leaves it closed, but a check
/// that ticket never listed reopens it rather than filing a second ticket.
#[test]
fn an_unlanded_close_of_a_sweep_owner_stays_closed_until_a_new_check_fails() {
    let mut conn = setup();
    let all = names(0..4);
    let fail = sweep(&mut conn, "aaaa", 1, &all[..3]);
    assert_eq!(post(&mut conn, &fail, 1), 200);
    let owner = repairs(&conn).unwrap()[0].owner.clone().unwrap();
    crate::upkeep::tests::apply(
        &mut conn,
        vec![Operation::Close {
            id: owner.to_string(),
            reason: "already fixed on staging".into(),
            include_ready: false,
        }],
        at(2),
    );
    let retry = sweep(&mut conn, "aaaa", 6, &all[..3]);
    assert_eq!(post(&mut conn, &retry, 6), 200);
    assert_eq!(ticket(&conn, owner.as_str()).status, Status::Closed);
    let wider = sweep(&mut conn, "aaaa", 11, &all);
    assert_eq!(post(&mut conn, &wider, 11), 200);
    assert_eq!(ticket(&conn, owner.as_str()).status, Status::Open);
    assert_eq!(all_tickets(&conn, at(11)).len(), 1);
    assert_eq!(checks_of(&conn, owner.as_str()), all);
    let rows = repairs(&conn).unwrap();
    assert!(rows.iter().all(|r| r.owner.as_ref() == Some(&owner)));
}

#[path = "resource_stalls_shed_native_routing_tests.rs"]
mod routing;

#[path = "resource_stalls_shed_native_wait_tests.rs"]
mod wait;
