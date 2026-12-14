//! Exercise the production poll, finish and upkeep entry points together.
use super::*;
use crate::upkeep::tests::{all_tickets, start, ticket};
use ignite_core::config::{Candidate, Os};
use ignite_core::ids::{CheckName, Commit};
use ignite_core::tipround::shared::{Command, Obstacle, Policy};
use ignite_core::traits::Clock;
use ignite_store::hub::open_in_memory;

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
        builds: std::collections::BTreeSet::default(),
        native: std::collections::BTreeMap::default(),
        advisory_families: std::collections::BTreeSet::new(),
        rotation: std::collections::BTreeSet::new(),
        matrix_minutes: std::collections::BTreeMap::new(),
        family_shares: false,
        behavior_paths: std::collections::BTreeSet::new(),
        preserve_prefixes: std::collections::BTreeSet::new(),
        protected: Some(std::collections::BTreeSet::new()),
        auto_freeze: false,
    };
    candidate_round::publish(&conn, &policy).unwrap();
    conn
}

fn pin(conn: &mut Connection, history: &[&str], now: Timestamp) -> Command {
    let staging = sha(history.last().unwrap());
    candidate_round::accept(conn, &staging, now, false).unwrap();
    let poll = Command::Poll {
        master: sha("aaaa"),
        staging: staging.clone(),
        history: history.iter().map(|c| sha(c)).collect(),
        platform: Os::Linux,
        green: None,
        revert: false,
    };
    assert_eq!(
        candidate_round::apply(conn, &poll, now).unwrap().selected,
        Some(staging)
    );
    poll
}

fn fail(conn: &mut Connection, commit: &str, infrastructure: bool, now: Timestamp) {
    let report = Command::Blocked {
        commit: sha(commit),
        platform: Os::Linux,
        broken_build: true,
        omitted: 0,
        obstacles: vec![Obstacle {
            check: CheckName::new("compile:all").unwrap(),
            cause: "machine build failure".into(),
            inputs: vec!["workspace".into()],
            broken_green: true,
            infrastructure,
            repair: None,
        }],
    };
    for _ in 0..2 {
        candidate_round::apply(conn, &report, now).unwrap();
    }
}

#[test]
fn three_empty_rounds_file_once_and_a_prefix_promotion_closes_the_ticket() {
    let clock = start();
    let now = clock.now();
    let mut conn = hub();
    let mut upkeep = Upkeep::new(None).unwrap();
    let mut history = Vec::new();
    for commit in ["bbbb", "cccc", "dddd"] {
        history.push(commit);
        pin(&mut conn, &history, now);
        fail(&mut conn, commit, false, now);
        let state = incidents::current(&conn).unwrap().unwrap();
        assert_eq!(state.view.empty_rounds as usize, history.len());
        upkeep.pass(&mut conn, now).unwrap();
        if history.len() < 3 {
            assert!(all_tickets(&conn, now).is_empty());
        }
    }
    let mut restarted = Upkeep::new(None).unwrap();
    restarted.pass(&mut conn, now).unwrap();
    let live = incidents::current(&conn).unwrap().unwrap();
    let id = live.view.ticket.unwrap();
    assert_eq!(
        all_tickets(&conn, now).len(),
        1,
        "{:?}",
        all_tickets(&conn, now)
            .iter()
            .map(|t| (&t.title, &t.labels))
            .collect::<Vec<_>>()
    );
    let filed = ticket(&conn, &id);
    assert_eq!(filed.priority, 0);
    assert_eq!(filed.status, Status::Open);
    assert!(filed.body.contains("machine build failure"));
    assert_eq!(
        filed.metadata["candidate_incident"]["rounds"]
            .as_array()
            .unwrap()
            .len(),
        6
    );
    conn.execute(
        "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at)
                   VALUES ('bbbb','cccc',?1)",
        [now.to_string()],
    )
    .unwrap();
    assert!(incidents::current(&conn).unwrap().is_none());
    restarted.pass(&mut conn, now).unwrap();
    assert_eq!(ticket(&conn, &id).status, Status::Closed);
    assert!(incidents::outstanding(&conn).unwrap().is_empty());
}

#[test]
fn an_unowned_machine_failure_escalates_immediately() {
    let now = start().now();
    let mut conn = hub();
    pin(&mut conn, &["bbbb"], now);
    fail(&mut conn, "bbbb", true, now);
    Upkeep::new(None).unwrap().pass(&mut conn, now).unwrap();
    assert_eq!(
        all_tickets(&conn, now).len(),
        1,
        "{:?}",
        all_tickets(&conn, now)
            .iter()
            .map(|t| (&t.title, &t.labels))
            .collect::<Vec<_>>()
    );
    assert_eq!(all_tickets(&conn, now)[0].priority, 0);
}

#[test]
fn a_poll_and_heartbeat_never_replace_results_and_expiry_retries_only_once() {
    let clock = start();
    let mut conn = hub();
    let poll = pin(&mut conn, &["bbbb"], clock.now());
    let mut upkeep = Upkeep::new(None).unwrap();
    let began = clock.now();
    clock.advance(STALE);
    let now = clock.now();
    conn.execute(
        "INSERT INTO machines(id,name,os,cores,memory_mb,version,last_seen)
                  VALUES ('m-1','local','linux',4,4000,'test',?1)",
        [now.to_string()],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO tip_claims(commit_sha,family,batch,machine,expires_at)
                  VALUES ('bbbb','lost',1,'gone',?1), ('bbbb','live',1,'m-1',?1),
                         ('cccc','unrelated',1,'gone',?1)",
        [now.plus_seconds(STALE).to_string()],
    )
    .unwrap();
    conn.execute(
        r#"INSERT INTO leases(name,holder,machine,expires_at,payload)
             VALUES ('tip','verify','gone',?1,'{"class":"tip","commit":"bbbb"}'),
                    ('other','land','gone',?1,'{"class":"land","commit":"bbbb"}'),
                    ('peer','verify','m-1',?1,'{"class":"tip","commit":"bbbb"}')"#,
        [now.plus_seconds(STALE).to_string()],
    )
    .unwrap();
    candidate_round::apply(&mut conn, &poll, now).unwrap();
    upkeep.pass(&mut conn, now).unwrap();
    let live = incidents::current(&conn).unwrap().unwrap();
    assert!(live.retried);
    let first = candidate_round::apply(&mut conn, &poll, now).unwrap();
    assert!(first.recovery.is_some());
    assert!(
        candidate_round::apply(&mut conn, &poll, now)
            .unwrap()
            .recovery
            .is_none()
    );
    assert_eq!(live.view.last_evidence_at, began);
    let count: i64 = conn
        .query_row("SELECT count(*) FROM tip_claims", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 2);
    let leases = ignite_store::hub::leases::list(&conn, now).unwrap();
    assert_eq!(leases.len(), 2);
    assert!(leases.iter().all(|l| l.name != "tip"));
    upkeep.pass(&mut conn, now).unwrap();
    assert_eq!(
        incidents::current(&conn).unwrap().unwrap().timeline.len(),
        live.timeline.len()
    );
    assert!(all_tickets(&conn, now).is_empty());
}

#[test]
fn recent_result_evidence_keeps_long_rounds_running_without_dispatch() {
    let clock = start();
    let mut conn = hub();
    pin(&mut conn, &["bbbb"], clock.now());
    candidate_round::apply(
        &mut conn,
        &Command::Reserve {
            commit: sha("bbbb"),
            platform: Os::Linux,
            checks: vec![(CheckName::new("unit:many").unwrap(), 1600.0)],
        },
        clock.now(),
    )
    .unwrap();
    clock.advance(8000.0);
    let now = clock.now();
    conn.execute("INSERT INTO records(machine,verb,class,queued_s,wall_s,cpu_s,peak_mb,outcome,commit_sha,ignite,at)
                   VALUES ('m-1','tip','tip',0,1000,800,2,'pass','bbbb','test',?1)",[now.to_string()]).unwrap();
    Upkeep::new(None).unwrap().pass(&mut conn, now).unwrap();
    let issue = incidents::current(&conn).unwrap().unwrap();
    assert_eq!(issue.view.last_evidence_at, now);
    assert_eq!(
        issue.view.estimated_reserved_finish_at,
        Some(now.plus_seconds(8000.0))
    );
    assert_eq!(issue.view.owner.as_deref(), Some("local"));
    assert!(!issue.retried);
    assert!(all_tickets(&conn, now).is_empty());
}

#[test]
fn repeated_broken_green_keeps_the_first_deadline_until_a_later_sha_builds() {
    let now = start().now();
    let mut conn = hub();
    pin(&mut conn, &["bbbb"], now);
    fail(&mut conn, "bbbb", false, now);
    let later = now.plus_seconds(3000.0);
    pin(&mut conn, &["bbbb", "cccc"], later);
    fail(&mut conn, "cccc", false, later);
    let issue = incidents::current(&conn).unwrap().unwrap();
    assert_eq!(issue.view.green_broken_at, Some(now));
    assert_eq!(issue.view.broken_commit, Some(sha("cccc")));
    pin(&mut conn, &["bbbb", "cccc", "dddd"], later);
    let restored = |commit: &str| Command::Restored {
        commit: sha(commit),
        platform: Os::Linux,
    };
    assert!(candidate_round::apply(&mut conn, &restored("bbbb"), later).is_err());
    candidate_round::apply(&mut conn, &restored("dddd"), later).unwrap();
    let issue = incidents::current(&conn).unwrap().unwrap();
    assert!(issue.view.green_broken_at.is_none());
    assert!(issue.view.obstacles.is_empty());
}

#[test]
fn stale_retry_cannot_reset_the_same_candidates_cpu_debits() {
    let clock = start();
    let mut conn = hub();
    let poll = pin(&mut conn, &["bbbb"], clock.now());
    let reserve = |name: &str| Command::Reserve {
        commit: sha("bbbb"),
        platform: Os::Linux,
        checks: vec![(CheckName::new(name).unwrap(), 10000.0)],
    };
    let first = candidate_round::apply(&mut conn, &reserve("unit:first"), clock.now()).unwrap();
    assert_eq!(first.admitted, 1);
    fail(&mut conn, "bbbb", false, clock.now());
    clock.advance(STALE);
    let now = clock.now();
    conn.execute(
        "INSERT INTO machines(id,name,os,cores,memory_mb,version,last_seen)
                  VALUES ('m-1','local','linux',4,4000,'test',?1)",
        [now.to_string()],
    )
    .unwrap();
    Upkeep::new(None).unwrap().pass(&mut conn, now).unwrap();
    let retried = candidate_round::apply(&mut conn, &poll, now).unwrap();
    assert_eq!(retried.selected, Some(sha("bbbb")));
    assert!(retried.recovery.is_some());
    let next = candidate_round::apply(&mut conn, &reserve("unit:second"), now).unwrap();
    assert_eq!(next.admitted, 0);
    assert!(next.shortfall.is_some());
    let repeated = candidate_round::apply(&mut conn, &reserve("unit:first"), now).unwrap();
    assert_eq!(repeated.admitted, 1);
}

#[test]
fn a_waiting_peer_cannot_retry_the_missing_platform_or_double_count_the_round() {
    let clock = start();
    let mut conn = hub();
    let mut policy = candidate_round::policy(&conn).unwrap().unwrap();
    policy
        .candidate
        .canonical_hosts
        .insert(Os::Macos, "absent".into());
    candidate_round::publish(&conn, &policy).unwrap();
    pin(&mut conn, &["bbbb"], clock.now());
    let waiting = Command::Waiting {
        commit: sha("bbbb"),
        platform: Os::Linux,
    };
    candidate_round::apply(&mut conn, &waiting, clock.now()).unwrap();
    clock.advance(STALE);
    let now = clock.now();
    conn.execute(
        "INSERT INTO machines(id,name,os,cores,memory_mb,version,last_seen)
                  VALUES ('m-1','local','linux',4,4000,'test',?1)",
        [now.to_string()],
    )
    .unwrap();
    let mut upkeep = Upkeep::new(None).unwrap();
    upkeep.pass(&mut conn, now).unwrap();
    let issue = incidents::current(&conn).unwrap().unwrap();
    assert!(!issue.retried);
    assert_eq!(issue.view.empty_rounds, 0);
    assert!(issue.view.resource.contains("absent"));
    let id = issue.view.ticket.unwrap();
    assert_eq!(ticket(&conn, &id).priority, 0);
    let finished = Command::Finished {
        commit: sha("bbbb"),
        platform: Os::Macos,
        broken_build: false,
    };
    for command in [&finished, &finished, &waiting] {
        candidate_round::apply(&mut conn, command, now).unwrap();
    }
    upkeep.pass(&mut conn, now).unwrap();
    let issue = incidents::current(&conn).unwrap().unwrap();
    assert_eq!(issue.view.empty_rounds, 1);
    assert_eq!(issue.view.ticket.as_ref(), Some(&id));
    assert_eq!(all_tickets(&conn, now).len(), 1);
}

#[test]
fn a_round_missing_every_listing_keeps_a_bounded_incident() {
    let now = start().now();
    let mut conn = hub();
    pin(&mut conn, &["bbbb"], now);
    let reported = ignite_core::tipround::shared::MAX_OBSTACLES + 40;
    let report = Command::Blocked {
        commit: sha("bbbb"),
        platform: Os::Linux,
        broken_build: false,
        omitted: 0,
        obstacles: (0..reported)
            .map(|n| Obstacle {
                check: CheckName::new(format!("test:case_{n}")).unwrap(),
                cause: "missing listing or peer result".into(),
                inputs: Vec::new(),
                broken_green: false,
                infrastructure: false,
                repair: None,
            })
            .collect(),
    };
    candidate_round::apply(&mut conn, &report, now).unwrap();
    Upkeep::new(None).unwrap().pass(&mut conn, now).unwrap();
    let view = incidents::current(&conn).unwrap().unwrap().view;
    assert_eq!(
        view.obstacles.len(),
        ignite_core::tipround::shared::MAX_OBSTACLES
    );
    assert_eq!(view.omitted_obstacles, 40);
    assert_eq!(view.obstacles[0].check.as_str(), "test:case_0");
}

/// A current verifier sends a sample of its missing results and counts the rest, so the
/// incident's totals have to include the count as well as the sample.
#[test]
fn a_sampled_report_counts_the_missing_results_it_left_out() {
    let now = start().now();
    let mut conn = hub();
    pin(&mut conn, &["bbbb"], now);
    let sample = ignite_core::tipround::shared::MAX_OBSTACLES;
    let report = Command::Blocked {
        commit: sha("bbbb"),
        platform: Os::Linux,
        broken_build: false,
        omitted: 1000,
        obstacles: (0..sample)
            .map(|n| Obstacle {
                check: CheckName::new(format!("test:case_{n}")).unwrap(),
                cause: "no result: not run on cygnus, past the candidate's CPU budget".into(),
                inputs: Vec::new(),
                broken_green: false,
                infrastructure: false,
                repair: None,
            })
            .collect(),
    };
    candidate_round::apply(&mut conn, &report, now).unwrap();
    Upkeep::new(None).unwrap().pass(&mut conn, now).unwrap();
    let view = incidents::current(&conn).unwrap().unwrap().view;
    assert_eq!(view.obstacles.len(), sample);
    assert_eq!(view.missing_results, 1000 + sample as u64);
    assert_eq!(view.omitted_obstacles, 1000);
    assert_eq!(view.resource, format!("{} missing results", 1000 + sample));
}

#[test]
fn closing_the_incident_ticket_while_master_is_behind_re_escalates_without_master_lag() {
    let clock = start();
    let mut conn = hub();
    landing(&mut conn, clock.now());
    fail_rounds(&mut conn, &["bbbb", "cccc", "dddd"], clock.now());
    Upkeep::new(None)
        .unwrap()
        .pass(&mut conn, clock.now())
        .unwrap();
    let incident = incidents::current(&conn)
        .unwrap()
        .unwrap()
        .view
        .ticket
        .unwrap();

    clock.advance(5.0 * 3600.0);
    assert!(
        crate::upkeep::justiciar::master_lag(&mut conn, clock.now())
            .unwrap()
            .is_empty(),
        "candidate mode suppresses master_lag while the incident ticket is open"
    );

    conn.execute(
        "UPDATE tickets SET status = 'closed', closed_at = ?1 WHERE id = ?2",
        params![clock.now().to_string(), incident],
    )
    .unwrap();
    assert!(
        crate::upkeep::justiciar::master_lag(&mut conn, clock.now())
            .unwrap()
            .is_empty(),
        "candidate mode suppresses master_lag even after the incident ticket closes past 240 minutes"
    );

    let immediate = Upkeep::new(None)
        .unwrap()
        .pass(&mut conn, clock.now())
        .unwrap();
    assert!(
        immediate.tickets_filed.is_empty(),
        "closing the incident ticket must not immediately reopen on stale pre-close rounds"
    );
    assert_eq!(ticket(&conn, &incident).status, Status::Closed);

    clock.advance(STALE);
    let report = Upkeep::new(None)
        .unwrap()
        .pass(&mut conn, clock.now())
        .unwrap();
    assert_eq!(report.tickets_filed, vec![incident.clone()]);
    assert_eq!(ticket(&conn, &incident).status, Status::Open);
    assert_eq!(ticket(&conn, &incident).priority, 0);
    assert_eq!(
        incidents::current(&conn).unwrap().unwrap().view.ticket,
        Some(incident.clone())
    );
    let lag_key = Signature::of_subject(
        crate::upkeep::justiciar::MASTER_LAG_SUBJECT,
        crate::upkeep::justiciar::LABEL,
    )
    .key();
    assert!(
        all_tickets(&conn, clock.now()).iter().all(|t| t
            .metadata
            .get("ignite_signature")
            .and_then(|v| v.as_str())
            != Some(lag_key.as_str())),
        "no master-lag ticket may be filed while candidate mode is active"
    );

    let second = Upkeep::new(None)
        .unwrap()
        .pass(&mut conn, clock.now())
        .unwrap();
    assert!(
        second.tickets_filed.is_empty(),
        "an open re-escalated incident ticket must not re-file on the next pass"
    );
}

#[test]
fn a_closed_incident_ticket_waits_for_a_post_close_round_before_reopening() {
    let clock = start();
    let mut conn = hub();
    let mut upkeep = Upkeep::new(None).unwrap();
    fail_rounds(&mut conn, &["bbbb", "cccc", "dddd"], clock.now());
    upkeep.pass(&mut conn, clock.now()).unwrap();
    let id = incidents::current(&conn)
        .unwrap()
        .unwrap()
        .view
        .ticket
        .unwrap();

    // An in-flight candidate pinned before the close did not include the fix.
    pin(&mut conn, &["bbbb", "cccc", "dddd", "eeee"], clock.now());
    clock.advance(10.0);
    conn.execute(
        "UPDATE tickets SET status = 'closed', closed_at = ?1 WHERE id = ?2",
        params![clock.now().to_string(), id],
    )
    .unwrap();

    clock.advance(7.0);
    assert!(
        upkeep
            .pass(&mut conn, clock.now())
            .unwrap()
            .tickets_filed
            .is_empty()
    );
    clock.advance(300.0);
    fail(&mut conn, "eeee", false, clock.now());
    assert!(
        upkeep
            .pass(&mut conn, clock.now())
            .unwrap()
            .tickets_filed
            .is_empty()
    );
    assert_eq!(ticket(&conn, &id).status, Status::Closed);

    // A candidate pinned after the close that still fails reopens the ticket immediately.
    clock.advance(10.0);
    pin(
        &mut conn,
        &["bbbb", "cccc", "dddd", "eeee", "ffff"],
        clock.now(),
    );
    clock.advance(60.0);
    fail(&mut conn, "ffff", false, clock.now());
    let reopened = upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(reopened.tickets_filed, vec![id.clone()]);
    assert_eq!(ticket(&conn, &id).status, Status::Open);
}

/// A ticket that landed on `staging` at `now`, which `master` lacks.
fn landing(conn: &mut Connection, now: Timestamp) {
    let landed = crate::upkeep::tests::apply(
        conn,
        vec![crate::upkeep::tests::create(
            "work",
            ignite_core::protocol::tickets::TicketType::Task,
            None,
            &[],
        )],
        now,
    );
    conn.execute(
        "UPDATE tickets SET landed_at = ?1 WHERE id = ?2",
        params![now.to_string(), landed[0]],
    )
    .unwrap();
}

/// One candidate round per commit, each pinned on the commits before it and failed.
fn fail_rounds(conn: &mut Connection, commits: &[&str], now: Timestamp) {
    let mut history = Vec::new();
    for commit in commits {
        history.push(*commit);
        pin(conn, &history, now);
        fail(conn, commit, false, now);
    }
}

#[test]
fn a_candidate_that_keeps_failing_gets_the_landings_freeze() {
    // On 2026-12-13 `auto_freeze = false` switched the freeze off while 14 candidate rounds
    // promoted nothing, and `master` stalled for 10.6 hours.
    use crate::upkeep::freeze;
    let clock = start();
    let mut conn = hub();
    landing(&mut conn, clock.now());
    fail_rounds(&mut conn, &["bbbb", "cccc"], clock.now());
    clock.advance(freeze::FREEZE_SECONDS + 60.0);
    let rules = ignite_core::config::Rules::default();
    let report = freeze::pass(&mut conn, &rules, clock.now()).unwrap();
    assert!(
        !report.frozen,
        "two failed rounds still leave the candidate in charge"
    );
    assert!(report.filed.is_empty());

    pin(&mut conn, &["bbbb", "cccc", "dddd"], clock.now());
    fail(&mut conn, "dddd", false, clock.now());
    let report = freeze::pass(&mut conn, &rules, clock.now()).unwrap();
    assert!(report.frozen);
    let titles: Vec<String> = all_tickets(&conn, clock.now())
        .into_iter()
        .map(|t| t.title)
        .collect();
    assert!(
        titles.iter().any(|t| t.starts_with("Postmortem")),
        "{titles:?}"
    );
}

const STALL_CHECK: &str = "oracle:baloth-prime";
const STALL_TAIL: &str = "assertion failed: the opponent sacrificed no land";

/// Records `aaaa` as the last verified tip and stores a failure of [`STALL_CHECK`] with the
/// last lines of its output, as the machine that ran it does. Returns the failure's key.
fn seed_stall(conn: &mut Connection, now: Timestamp) -> ignite_core::protocol::hub::ResultKey {
    use ignite_core::ids::{InputHash, MachineId, RecordId};
    use ignite_core::protocol::Outcome;
    use ignite_core::protocol::hub::{NewResult, ResultCost, ResultKey, TipState, TipVerified};
    use ignite_store::hub::{results, tips};
    tips::seen(conn, "aaaa", now).unwrap();
    let verified = TipVerified {
        commit: sha("aaaa"),
        machine: MachineId::new("m-1").unwrap(),
        state: TipState::Verified,
        regression_passes: Some(Vec::new()),
        regression_absences: None,
        regression_listed: None,
        failure: None,
        failed_descendant: None,
    };
    tips::verified(conn, &verified, now).unwrap();
    let key = ResultKey {
        check: CheckName::new(STALL_CHECK).unwrap(),
        hash: InputHash::new("b".repeat(64)).unwrap(),
        platform: Some(Os::Linux),
    };
    results::store(
        conn,
        &[NewResult {
            key: key.clone(),
            outcome: Outcome::Fail,
            machine: MachineId::new("m-1").unwrap(),
            record: RecordId(7),
            output: Some("/home/someone/runs/7/output.log".into()),
            tail: Some(format!("running {STALL_CHECK}\n{STALL_TAIL}")),
            cost: ResultCost::default(),
            areas: Vec::new(),
            stage: None,
        }],
        now,
    )
    .unwrap();
    key
}

/// A newer landing `commit` becomes the candidate, and its round fails `key` again.
fn fail_round(
    conn: &mut Connection,
    history: &[&str],
    key: &ignite_core::protocol::hub::ResultKey,
    now: Timestamp,
) -> ignite_core::protocol::hub::TipCheckFailures {
    use ignite_store::hub::tips;
    let commit = *history.last().unwrap();
    tips::seen(conn, commit, now).unwrap();
    pin(conn, history, now);
    let failures = ignite_core::protocol::hub::TipCheckFailures {
        commit: sha(commit),
        checks: vec![key.clone()],
    };
    tips::note_check_failures(conn, &failures).unwrap();
    let report = Command::Blocked {
        commit: sha(commit),
        platform: Os::Linux,
        broken_build: false,
        omitted: 0,
        obstacles: vec![Obstacle {
            check: key.check.clone(),
            cause: "failed".into(),
            inputs: vec!["engine/cards".into()],
            broken_green: false,
            infrastructure: false,
            repair: None,
        }],
    };
    candidate_round::apply(conn, &report, now).unwrap();
    failures
}

/// A worker who cannot reproduce the failure on their own machine closes its regression.
fn close_as_not_reproducible(conn: &mut Connection, id: &str, now: Timestamp) {
    let close = ignite_core::protocol::tickets::BatchRequest {
        preconditions: Vec::new(),
        ops: vec![Operation::Close {
            id: id.to_owned(),
            reason: "Not reproducible".into(),
            include_ready: false,
        }],
    };
    ignite_store::hub::batch::apply(conn, &close, "worker", "m-2", now).unwrap();
}

/// Reproduces the stall of 2026-12-13: one oracle check failed at three consecutive tips while
/// landings kept arriving, no round's own search ran, and its regression ticket was closed as
/// not reproducible while the candidate still failed it. The pool must still search the first
/// failing range, the failure's output must be readable from the hub, and the incident must
/// keep an owner until `master` moves.
#[test]
fn a_repeated_failure_is_searched_and_stays_owned_after_its_regression_closes() {
    let author = crate::upkeep::filing::Author {
        actor: "m-1",
        machine: "m-1",
    };
    let clock = start();
    let mut conn = hub();
    let mut upkeep = Upkeep::new(None).unwrap();
    let key = seed_stall(&mut conn, clock.now());
    let mut history = Vec::new();
    let mut regression: Option<String> = None;
    for commit in ["bbbb", "cccc", "dddd"] {
        clock.advance(600.0);
        let now = clock.now();
        history.push(commit);
        let failures = fail_round(&mut conn, &history, &key, now);
        crate::upkeep::regressions::file_streaks(
            &mut conn,
            author,
            &failures,
            now.plus_seconds(2.0),
        )
        .unwrap();
        if regression.is_none() {
            regression = conn
                .query_row(
                    "SELECT ticket FROM regressions WHERE check_name = ?1",
                    [STALL_CHECK],
                    |row| row.get(0),
                )
                .optional()
                .unwrap();
            if let Some(id) = &regression {
                // Its ticket shows the failure's last lines, not only a path on another
                // machine's disk.
                let filed = ticket(&conn, id);
                assert!(filed.body.contains(STALL_TAIL), "{}", filed.body);
                close_as_not_reproducible(&mut conn, id, now.plus_seconds(3.0));
            }
        }
        upkeep.pass(&mut conn, now.plus_seconds(4.0)).unwrap();
        if commit == "cccc" {
            // Two rounds have failed, short of the three that file a ticket anyway, but the
            // closed regression left the failure unowned, so the incident filed its ticket.
            let live = incidents::current(&conn).unwrap().unwrap();
            assert_eq!(live.view.empty_rounds, 2);
            let id = live
                .view
                .ticket
                .clone()
                .expect("the incident filed a ticket");
            assert_eq!(live.view.owner.as_deref(), Some(id.as_str()));
            let incident = ticket(&conn, &id);
            assert_eq!(incident.status, Status::Open);
            assert_eq!(incident.priority, 0);
            assert!(incident.body.contains(STALL_CHECK), "{}", incident.body);
        }
    }
    let now = clock.now().plus_seconds(4.0);
    assert!(regression.is_some(), "the streak filed a regression");
    // The streak queued a culprit search of the first failing range, `aaaa..bbbb`, which no
    // newer tip can replace.
    let (attribution, first_bad, last_good): (Option<String>, String, String) = conn
        .query_row(
            "SELECT landing_attribution, first_bad, last_good FROM regressions
             WHERE check_name = ?1",
            [STALL_CHECK],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    let attribution = attribution.expect("a culprit search is queued");
    assert!(attribution.contains("engine/cards"), "{attribution}");
    assert_eq!((first_bad.as_str(), last_good.as_str()), ("bbbb", "aaaa"));
    // The incident stays owned by its ticket until `master` moves.
    let live = incidents::current(&conn).unwrap().unwrap();
    let id = live
        .view
        .ticket
        .clone()
        .expect("the incident keeps its ticket");
    assert!(live.view.owner.is_some());
    upkeep.pass(&mut conn, now).unwrap();
    assert_eq!(ticket(&conn, &id).status, Status::Open);
    // Once `master` contains the oldest landing, the incident and its ticket close.
    conn.execute(
        "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at) VALUES ('bbbb','dddd',?1)",
        [now.to_string()],
    )
    .unwrap();
    upkeep.pass(&mut conn, now).unwrap();
    assert_eq!(ticket(&conn, &id).status, Status::Closed);
}
