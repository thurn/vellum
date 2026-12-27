//! Tests for when `candidate-incident` suppresses escalation because every
//! obstacle is already owned, already fixed on staging, or a transient
//! `Unreported` drop from a single round.

use super::*;
use crate::upkeep::tests::{all_tickets, except_silent, start, ticket};
use ignite_core::config::{Candidate, Os};
use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::tickets::{BatchRequest, Operation};
use ignite_core::tipround::shared::{Command, FAILED_CHECK, Obstacle, Policy};
use ignite_core::traits::Clock;
use ignite_store::hub::{batch, open_in_memory, tips};

fn sha(value: &str) -> Commit {
    Commit::new(value).unwrap()
}

fn hub() -> Connection {
    let conn = open_in_memory().unwrap();
    let policy = Policy {
        candidate: Candidate {
            enabled: true,
            revert_first: true,
            landings: 1,
            canonical_hosts: [(Os::Linux, "local".into())].into(),
            ..Candidate::default()
        },
        protected: Some(std::collections::BTreeSet::new()),
        ..Policy::default()
    };
    candidate_round::publish(&conn, &policy).unwrap();
    conn
}

fn pin(conn: &mut Connection, history: &[&str], now: Timestamp) {
    let staging = sha(history.last().unwrap());
    tips::seen(conn, staging.as_str(), now).unwrap();
    candidate_round::accept(conn, &staging, now, false).unwrap();
    let poll = Command::Poll {
        master: sha("aaaa"),
        staging: staging.clone(),
        history: history.iter().map(|c| sha(c)).collect(),
        platform: Os::Linux,
        built: None,
        revert: false,
    };
    assert_eq!(
        candidate_round::apply(conn, &poll, now).unwrap().selected,
        Some(staging)
    );
}

fn block_with(conn: &mut Connection, commit: &str, obstacle: Obstacle, now: Timestamp) {
    let report = Command::Blocked {
        commit: sha(commit),
        platform: Os::Linux,
        broken_build: obstacle.broken_build,
        omitted: 0,
        obstacles: vec![obstacle],
    };
    candidate_round::apply(conn, &report, now).unwrap();
}

fn failed_check(check: &str) -> Obstacle {
    Obstacle {
        check: CheckName::new(check).unwrap(),
        cause: FAILED_CHECK.into(),
        inputs: vec!["src/lib.rs".into()],
        broken_build: false,
        infrastructure: false,
        repair: None,
    }
}

fn unreported(check: &str) -> Obstacle {
    Obstacle {
        check: CheckName::new(check).unwrap(),
        cause: "incomplete on local (Unreported)".into(),
        inputs: Vec::new(),
        broken_build: false,
        infrastructure: false,
        repair: None,
    }
}

fn open_regression(conn: &mut Connection, check: &str, now: Timestamp) -> String {
    let created = crate::upkeep::tests::apply(
        conn,
        vec![crate::upkeep::tests::create(
            &format!("Regression: {check}"),
            TicketType::Bug,
            None,
            &[],
        )],
        now,
    );
    let id = created[0].clone();
    conn.execute(
        "INSERT INTO regressions(check_name, state, ticket, first_bad, last_good)
         VALUES (?1, 'open', ?2, 'bbbb', 'aaaa')",
        params![check, id],
    )
    .unwrap();
    id
}

#[test]
fn preflight_keeps_its_attempt_while_the_verifier_makes_progress_on_a_revert() {
    use ignite_core::ids::{Handle, MachineId};
    use ignite_core::protocol::hub::Heartbeat;
    use ignite_core::tipround::TipActivity;

    let clock = start();
    let mut conn = hub();
    let pinned_at = clock.now();
    pin(&mut conn, &["bbbb"], pinned_at);
    let platform = Os::Linux;
    let request = Command::Begin {
        commit: sha("bbbb"),
        platform,
    };
    let serial = candidate_round::apply(&mut conn, &request, pinned_at)
        .unwrap()
        .serial
        .unwrap();
    let probe = |check: &str| Command::Attempt {
        serial,
        request: Box::new(Command::Probe {
            platform,
            checks: vec![CheckName::new(check).unwrap()],
        }),
    };
    let build = probe("compile:all");
    assert_eq!(
        candidate_round::apply(&mut conn, &build, pinned_at)
            .unwrap()
            .admitted,
        1
    );
    clock.advance(STALE);
    let now = clock.now();
    conn.execute(
        "INSERT INTO machines(id,name,os,cores,memory_mb,version,last_seen)
         VALUES ('m-1','local','linux',4,4000,'test',?1)",
        [now.to_string()],
    )
    .unwrap();
    // The build reports its result at the proposed revert.
    conn.execute(
        "INSERT INTO records(machine,verb,class,queued_s,wall_s,cpu_s,peak_mb,outcome,commit_sha,ignite,at)
         VALUES ('m-1','build','tip',0,1000,800,2,'pass','cccc','test',?1)",
        [now.to_string()],
    )
    .unwrap();
    let beat = Heartbeat {
        machine: MachineId::new("m-1").unwrap(),
        version: "test".into(),
        tip_activity: Some(TipActivity {
            commit: sha("bbbb"),
            handle: Handle::new("T-1").unwrap(),
            progress_at: now,
        }),
        booted_at: None,
        toolchains: None,
        operations: vec![],
        workers: vec![],
        cli_apps: vec![],
        families: None,
        capacity: None,
        sample: None,
        tree_volumes: None,
        tip_rounds_without_verdict: None,
    };
    fleet::heartbeat(&mut conn, &beat, now).unwrap();
    let mut upkeep = Upkeep::new(None).unwrap();
    upkeep.pass(&mut conn, now).unwrap();
    let validator = probe("catalog:references");
    assert_eq!(
        candidate_round::apply(&mut conn, &validator, now)
            .unwrap()
            .admitted,
        1
    );
    let issue = incidents::current(&conn).unwrap().unwrap();
    assert_eq!(issue.view.last_evidence_at, pinned_at);
    assert!(!issue.retried);

    // A fresh heartbeat with the same old progress no longer protects the attempt.
    clock.advance(STALE);
    fleet::heartbeat(&mut conn, &beat, clock.now()).unwrap();
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert!(incidents::current(&conn).unwrap().unwrap().retried);
    assert!(candidate_round::apply(&mut conn, &validator, clock.now()).is_err());
}

#[test]
fn owned_regression_obstacles_do_not_escalate_candidate_incident() {
    let clock = start();
    let mut conn = hub();
    let mut upkeep = Upkeep::new(None).unwrap();
    let check = "startup:count";
    let reg = open_regression(&mut conn, check, clock.now());

    let mut history = Vec::new();
    for commit in ["bbbb", "cccc", "dddd"] {
        clock.advance(60.0);
        history.push(commit);
        pin(&mut conn, &history, clock.now());
        block_with(&mut conn, commit, failed_check(check), clock.now());
    }

    let report = upkeep.pass(&mut conn, clock.now()).unwrap();
    assert!(
        report.tickets_filed.is_empty(),
        "an open regression already owns the only failing check"
    );
    assert!(
        incidents::current(&conn)
            .unwrap()
            .unwrap()
            .view
            .ticket
            .is_none()
    );

    // Closing the regression without a landed fix makes the failure orphaned and escalates.
    clock.advance(10.0);
    let close = BatchRequest {
        preconditions: Vec::new(),
        ops: vec![Operation::Close {
            id: reg,
            reason: "Not reproducible".into(),
            include_ready: false,
        }],
    };
    batch::apply(&mut conn, &close, "worker", "m-2", clock.now()).unwrap();

    let escalated = upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(escalated.tickets_filed.len(), 1);
}

#[test]
fn repaired_regression_waits_until_next_candidate_or_stale() {
    let clock = start();
    let mut conn = hub();
    let mut upkeep = Upkeep::new(None).unwrap();
    let check = "startup:count";
    let reg = open_regression(&mut conn, check, clock.now());

    let mut history = Vec::new();
    for commit in ["bbbb", "cccc", "dddd"] {
        clock.advance(60.0);
        history.push(commit);
        pin(&mut conn, &history, clock.now());
        block_with(&mut conn, commit, failed_check(check), clock.now());
    }

    // The regression lands a fix after `dddd` was pinned, so `dddd` predates the fix.
    clock.advance(30.0);
    fixture::land_regression(&conn, &reg, "eeee", clock.now());

    let waiting = upkeep.pass(&mut conn, clock.now()).unwrap();
    assert!(
        waiting.tickets_filed.is_empty(),
        "a fix landed after the failed candidate was pinned; wait for the next candidate"
    );

    // A candidate pinned after the fix landed that still fails must escalate.
    clock.advance(30.0);
    history.push("eeee");
    pin(&mut conn, &history, clock.now());

    // The fix is the pin itself. No verifier has reported on this check yet.
    for other in [None, Some("startup:other")] {
        clock.advance(10.);
        if let Some(other) = other {
            pass_check(&conn, "eeee", other, "linux", clock.now());
        }
        let report = upkeep.pass(&mut conn, clock.now()).unwrap();
        assert!(report.tickets_filed.is_empty());
        let live = incidents::current(&conn).unwrap().unwrap();
        assert_eq!(live.view.obstacles, [failed_check(check)]);
        assert!(live.view.ticket.is_none());
        assert!(!incidents::promoted(&conn, &sha("bbbb")).unwrap());
    }

    block_with(&mut conn, "eeee", failed_check(check), clock.now());

    let escalated = upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(escalated.tickets_filed.len(), 1);
}

#[test]
fn single_transient_unreported_round_does_not_reopen_closed_incident() {
    let clock = start();
    let mut conn = hub();
    let mut upkeep = Upkeep::new(None).unwrap();

    let mut history = Vec::new();
    for commit in ["bbbb", "cccc", "dddd"] {
        clock.advance(60.0);
        history.push(commit);
        pin(&mut conn, &history, clock.now());
        block_with(&mut conn, commit, failed_check("unit:broken"), clock.now());
    }
    upkeep.pass(&mut conn, clock.now()).unwrap();
    let id = incidents::current(&conn)
        .unwrap()
        .unwrap()
        .view
        .ticket
        .unwrap();

    clock.advance(10.0);
    conn.execute(
        "UPDATE tickets SET status = 'closed', closed_at = ?1 WHERE id = ?2",
        params![clock.now().to_string(), id],
    )
    .unwrap();

    // First and second transient Unreported rounds after close must not reopen the incident.
    for commit in ["eeee", "ffff"] {
        clock.advance(60.0);
        history.push(commit);
        pin(&mut conn, &history, clock.now());
        block_with(&mut conn, commit, unreported("oracle:case"), clock.now());
        let pass = upkeep.pass(&mut conn, clock.now()).unwrap();
        assert!(
            pass.tickets_filed.is_empty(),
            "transient Unreported round {commit} must not reopen the incident"
        );
        assert_eq!(ticket(&conn, &id).status, Status::Closed);
    }

    // A third consecutive Unreported round indicates a persistent stall and reopens it.
    clock.advance(60.0);
    history.push("1111");
    pin(&mut conn, &history, clock.now());
    block_with(&mut conn, "1111", unreported("oracle:case"), clock.now());
    let reopened = upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(reopened.tickets_filed, vec![id.clone()]);
    assert_eq!(ticket(&conn, &id).status, Status::Open);
    assert_eq!(all_tickets(&conn, clock.now()).len(), 1);
}

#[test]
fn a_timeout_does_not_report_the_same_completed_round_again() {
    let clock = start();
    let mut conn = hub();
    let mut upkeep = Upkeep::new(None).unwrap();
    let mut history = Vec::new();
    let mut id = None;
    for (commit, check) in [("bbbb", "unit:first"), ("cccc", "unit:second")] {
        clock.advance(60.0);
        history.push(commit);
        pin(&mut conn, &history, clock.now());
        block_with(&mut conn, commit, failed_check(check), clock.now());
        let pass = upkeep.pass(&mut conn, clock.now()).unwrap();
        assert_eq!(pass.tickets_filed.len(), 1);
        let id = id.get_or_insert_with(|| pass.tickets_filed[0].clone());
        assert_eq!(&pass.tickets_filed[0], id);
        clock.advance(10.0);
        crate::upkeep::tests::apply(
            &mut conn,
            vec![Operation::Close {
                id: id.clone(),
                reason: "The fix is on staging.".into(),
                include_ready: false,
            }],
            clock.now(),
        );
    }
    let id = id.unwrap();
    // The verifier is available to retry. Neither a timeout nor a hub restart
    // supplies a new verdict on the second check.
    for _ in 0..2 {
        clock.advance(STALE);
        conn.execute(
            "INSERT INTO machines(id,name,os,cores,memory_mb,version,last_seen)
             VALUES ('m-1','local','linux',4,4000,'test',?1)
             ON CONFLICT(id) DO UPDATE SET last_seen=excluded.last_seen",
            [clock.now().to_string()],
        )
        .unwrap();
        let pass = Upkeep::new(None)
            .unwrap()
            .pass(&mut conn, clock.now())
            .unwrap();
        assert!(pass.tickets_filed.is_empty());
        assert_eq!(ticket(&conn, &id).status, Status::Closed);
    }
    // Losing the verifier is a different reason to intervene in the same round.
    clock.advance(STALE);
    let pass = upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(
        except_silent(&conn, &pass.tickets_filed),
        std::slice::from_ref(&id)
    );
    let reopened = ticket(&conn, &id);
    assert_eq!(reopened.status, Status::Open);
    assert!(reopened.body.contains("unavailable canonical verifier"));
    let evidence = &reopened.metadata["candidate_incident"]["evidence"];
    assert_eq!(evidence["candidate"], "cccc");
    assert_eq!(evidence["empty_rounds"], 2);
    assert!(
        evidence["resource"]
            .as_str()
            .unwrap()
            .contains("unavailable canonical verifier")
    );
}

#[test]
fn running_post_close_candidate_waits_for_completion_before_reopening() {
    let clock = start();
    let mut conn = hub();
    let mut upkeep = Upkeep::new(None).unwrap();

    let mut history = Vec::new();
    for commit in ["bbbb", "cccc", "dddd"] {
        clock.advance(60.0);
        history.push(commit);
        pin(&mut conn, &history, clock.now());
        block_with(&mut conn, commit, failed_check("unit:broken"), clock.now());
    }
    upkeep.pass(&mut conn, clock.now()).unwrap();
    let id = incidents::current(&conn)
        .unwrap()
        .unwrap()
        .view
        .ticket
        .unwrap();

    clock.advance(10.0);
    conn.execute(
        "UPDATE tickets SET status = 'closed', closed_at = ?1 WHERE id = ?2",
        params![clock.now().to_string(), id],
    )
    .unwrap();

    // A post-close round finishes, and a newer candidate is pinned before upkeep runs.
    clock.advance(60.0);
    history.push("eeee");
    pin(&mut conn, &history, clock.now());
    block_with(&mut conn, "eeee", failed_check("unit:broken"), clock.now());

    clock.advance(10.0);
    history.push("ffff");
    pin(&mut conn, &history, clock.now());

    let while_running = upkeep.pass(&mut conn, clock.now()).unwrap();
    assert!(
        while_running.tickets_filed.is_empty(),
        "a newer candidate is already running; wait for it to finish"
    );
    assert_eq!(ticket(&conn, &id).status, Status::Closed);

    // Once that running candidate fails, the incident reopens.
    clock.advance(60.0);
    block_with(&mut conn, "ffff", failed_check("unit:broken"), clock.now());
    let reopened = upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(reopened.tickets_filed, vec![id.clone()]);
    assert_eq!(ticket(&conn, &id).status, Status::Open);
}

#[test]
fn a_new_pin_cannot_hide_an_unowned_check_beside_an_owned_failure() {
    use ignite_core::ids::{InputHash, MachineId};
    use ignite_core::protocol::hub::{ResultKey, TipFailure, TipState, TipVerified};

    let clock = start();
    let mut conn = hub();
    let mut upkeep = Upkeep::new(None).unwrap();
    let check = "rust:partners";
    let owned = "autoplay:game";
    let existing = open_regression(&mut conn, owned, clock.now());

    tips::seen(&conn, "aaaa", clock.now()).unwrap();
    tips::verified(
        &conn,
        &TipVerified {
            commit: sha("aaaa"),
            machine: MachineId::new("m-1").unwrap(),
            state: TipState::Verified,
            regression_passes: Some(Vec::new()),
            regression_absences: None,
            regression_listed: None,
            failure: None,
            failed_descendant: None,
        },
        clock.now(),
    )
    .unwrap();

    clock.advance(60.0);
    pin(&mut conn, &["bbbb"], clock.now());
    tips::verified(
        &conn,
        &TipVerified {
            commit: sha("bbbb"),
            machine: MachineId::new("m-1").unwrap(),
            state: TipState::Failed,
            regression_passes: None,
            regression_absences: None,
            regression_listed: None,
            failure: Some(TipFailure {
                checks: [check, owned]
                    .map(|name| ResultKey {
                        check: CheckName::new(name).unwrap(),
                        hash: InputHash::new("b".repeat(64)).unwrap(),
                        platform: Some(Os::Linux),
                    })
                    .to_vec(),
                unverified_commits: Vec::new(),
            }),
            failed_descendant: None,
        },
        clock.now(),
    )
    .unwrap();
    // Let the active verifier finish its search before filing a second repair.
    assert!(
        upkeep
            .pass(&mut conn, clock.now())
            .unwrap()
            .tickets_filed
            .is_empty()
    );
    block_with(&mut conn, "bbbb", failed_check(check), clock.now());
    clock.advance(60.0);
    pin(&mut conn, &["bbbb", "cccc"], clock.now());
    let reply = candidate_round::apply(&mut conn, &Command::Recovery, clock.now()).unwrap();
    assert_eq!(reply.failed_tip, Some(sha("bbbb")));
    assert_eq!(reply.recovery.unwrap().candidate, sha("cccc"));

    // Checks with the same first bad commit share one regression ticket.
    let report = upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(report.tickets_filed, std::slice::from_ref(&existing));
    assert_eq!(ticket(&conn, &existing).status, Status::Open);
    let owners = tips::open_regressions(&conn).unwrap();
    assert!(owners.contains(&(owned.into(), existing.clone())));
    assert!(owners.contains(&(check.into(), existing)));
    assert!(
        incidents::current(&conn)
            .unwrap()
            .unwrap()
            .view
            .ticket
            .is_none()
    );
}

#[test]
fn a_failed_check_without_a_tip_verdict_gets_an_incident_on_the_first_round() {
    let now = start().now();
    let mut conn = hub();
    let mut upkeep = Upkeep::new(None).unwrap();
    pin(&mut conn, &["bbbb"], now);
    block_with(&mut conn, "bbbb", failed_check("pytest:grant"), now);
    let report = upkeep.pass(&mut conn, now).unwrap();
    assert_eq!(report.tickets_filed.len(), 1);
    let inc = ticket(&conn, &report.tickets_filed[0]);
    assert_eq!(inc.status, Status::Open);
    assert_eq!(inc.priority, 0);
    assert!(inc.labels.iter().any(|label| label == "incident"));
    assert!(
        upkeep
            .pass(&mut conn, now)
            .unwrap()
            .tickets_filed
            .is_empty()
    );
}

#[test]
fn changing_failure_signatures_keep_one_stall_and_an_accountable_owner() {
    let clock = start();
    let mut conn = hub();
    let mut upkeep = Upkeep::new(None).unwrap();

    // Three rounds fail on three different checks while `bbbb` remains the oldest
    // outstanding landing.
    let rounds = [
        ("bbbb", "unit:first"),
        ("cccc", "unit:second"),
        ("dddd", "unit:third"),
    ];
    let mut history = Vec::new();
    for (commit, check) in rounds {
        clock.advance(60.0);
        history.push(commit);
        pin(&mut conn, &history, clock.now());
        // A running round must never name a machine as the incident owner.
        let running = incidents::current(&conn).unwrap().unwrap();
        assert_eq!(running.view.owner, None);
        block_with(&mut conn, commit, failed_check(check), clock.now());
    }

    let pass = upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(pass.tickets_filed.len(), 1);
    let ticket_id = pass.tickets_filed[0].clone();

    let live = incidents::current(&conn).unwrap().unwrap();
    assert_eq!(live.view.empty_rounds, 3);
    assert_eq!(live.view.ticket.as_deref(), Some(ticket_id.as_str()));
    assert_eq!(live.view.owner.as_deref(), Some(ticket_id.as_str()));

    let row_count: i64 = conn
        .query_row(
            "SELECT count(*) FROM incidents WHERE oldest_outstanding_landing = ?1",
            [sha("bbbb").as_str()],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        row_count, 1,
        "different signatures must not split the stall"
    );

    // Pinning a fourth candidate preserves the accountable ticket as owner.
    clock.advance(60.0);
    history.push("eeee");
    pin(&mut conn, &history, clock.now());
    let next = incidents::current(&conn).unwrap().unwrap();
    assert_eq!(next.view.owner.as_deref(), Some(ticket_id.as_str()));
}

#[test]
fn closed_incident_ticket_is_no_longer_named_as_active_owner() {
    let clock = start();
    let mut conn = hub();
    let mut upkeep = Upkeep::new(None).unwrap();

    let mut history = Vec::new();
    for (commit, check) in [
        ("bbbb", "unit:first"),
        ("cccc", "unit:second"),
        ("dddd", "unit:third"),
    ] {
        clock.advance(60.0);
        history.push(commit);
        pin(&mut conn, &history, clock.now());
        block_with(&mut conn, commit, failed_check(check), clock.now());
    }

    let pass = upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(pass.tickets_filed.len(), 1);
    let ticket_id = pass.tickets_filed[0].clone();

    // Close the incident ticket while a new candidate starts running.
    clock.advance(60.0);
    conn.execute(
        "UPDATE tickets SET status = 'closed', closed_at = ?2 WHERE id = ?1",
        rusqlite::params![ticket_id.as_str(), clock.now().to_string()],
    )
    .unwrap();
    history.push("eeee");
    pin(&mut conn, &history, clock.now());

    // Live reads and upkeep must not name the closed ticket as the incident owner, while
    // keeping `view.ticket` so upkeep does not re-escalate before `stalled_after_close`.
    let current = incidents::current(&conn).unwrap().unwrap();
    assert_eq!(current.view.owner, None);
    assert_eq!(current.view.ticket.as_deref(), Some(ticket_id.as_str()));

    let pass = upkeep.pass(&mut conn, clock.now()).unwrap();
    assert!(pass.tickets_filed.is_empty());
    let after = incidents::current(&conn).unwrap().unwrap();
    assert_eq!(after.view.owner, None);
    assert_eq!(after.view.ticket.as_deref(), Some(ticket_id.as_str()));
}

#[path = "incident_fixture.rs"]
pub(in crate::upkeep) mod fixture;
use crate::routes::dispatch::tests::{free, post};
use fixture::{pass_check, replacement};

#[test]
fn repaired_incident_waits_past_release_but_a_new_failure_wakes_it() {
    use ignite_core::protocol::hub::{ResultKey, TipCheckFailures};
    let clock = start();
    let (mut conn, id) = replacement(clock.now(), "cccc");
    clock.advance(STALE - 60.);
    pass_check(&conn, "dddd", "unit:socket", "linux", clock.now());
    // A timed release remains held at the deadline itself.
    clock.advance(61.);
    let ask = free("m-1", &["next"]);
    assert_eq!(
        post(&mut conn, "/next", &ask, clock.now()).1,
        serde_json::Value::Null
    );
    Upkeep::new(None)
        .unwrap()
        .pass(&mut conn, clock.now())
        .unwrap();
    let live = incidents::current(&conn).unwrap().unwrap().view;
    assert_eq!(live.owner.as_ref(), Some(&id));
    assert!(live.obstacles.is_empty());
    assert!(!live.resource.contains("socket"));
    let open = ticket(&conn, &id);
    assert_eq!(open.status, Status::Open);
    assert!(!open.body.contains("socket"));
    assert_eq!(
        open.metadata["candidate_incident"]["evidence"]["candidate"],
        "dddd"
    );
    // Another batch advances the deadline again before the next upkeep pass.
    clock.advance(STALE - 30.);
    pass_check(&conn, "dddd", "unit:other", "linux", clock.now());
    assert_eq!(
        post(&mut conn, "/next", &ask, clock.now()).1,
        serde_json::Value::Null
    );
    tips::note_check_failures(
        &mut conn,
        &TipCheckFailures {
            commit: sha("dddd"),
            checks: vec![ResultKey {
                check: "unit:new".parse().unwrap(),
                hash: "c".repeat(64).parse().unwrap(),
                platform: Some(Os::Linux),
            }],
        },
    )
    .unwrap();
    assert_eq!(post(&mut conn, "/next", &ask, clock.now()).1["ticket"], id);
}

#[test]
fn a_pass_must_cover_the_failure_and_include_its_repair() {
    for (fix, commit, check, os) in [
        ("eeee", "dddd", "unit:socket", "linux"),
        ("cccc", "cccc", "unit:socket", "linux"),
        ("cccc", "dddd", "unit:socket", "macos"),
        ("cccc", "dddd", "unit:different", "linux"),
    ] {
        let clock = start();
        let (mut conn, id) = replacement(clock.now(), fix);
        clock.advance(STALE + 1.);
        pass_check(&conn, "dddd", "unit:progress", "linux", clock.now());
        pass_check(&conn, commit, check, os, clock.now());
        assert_eq!(
            post(&mut conn, "/next", &free("m-1", &["next"]), clock.now()).1["ticket"],
            id,
            "repair {fix}, pass at {commit} for {check} on {os}"
        );
    }
}

#[path = "incident_wait_tests.rs"]
mod wait_tests;
