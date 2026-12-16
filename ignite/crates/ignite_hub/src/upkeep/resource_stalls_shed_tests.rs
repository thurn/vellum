use ignite_core::config::Os;
use ignite_core::dispatch_pressure::{BUILD_LIMIT_WAIT, BUILD_SLOT_WAIT};
use ignite_core::ids::TicketId;
use ignite_core::protocol::emergency::{Allowance, Emergency, EmergencyScope};
use ignite_core::protocol::machine_state::{MachineSnapshot, StartBlock};
use ignite_core::protocol::tickets::{BatchRequest, Operation, TicketFields, TicketType};
use ignite_store::hub::{self, batch, emergency, shed, tickets};
use rusqlite::{Connection, params};

use super::{Upkeep, at, healthy, machine, record};

fn create_ticket(conn: &mut Connection, fields: TicketFields, parent: Option<&str>) -> TicketId {
    let batch::BatchOutcome::Applied(reply) = batch::apply(
        conn,
        &BatchRequest {
            preconditions: Vec::new(),
            ops: vec![Operation::Create {
                request_key: None,
                fields,
                parent: parent.map(str::to_owned),
                deps: Vec::new(),
            }],
        },
        "tester",
        "",
        at(0),
    )
    .unwrap() else {
        panic!("batch create conflicted");
    };
    reply.results[0].id.clone()
}

fn claim_on(conn: &Connection, id: &TicketId, machine: &str, session: &str, minute: u32) {
    conn.execute(
        "UPDATE tickets SET status = 'in_progress', machine = ?2, session = ?3, claimed_at = ?4
         WHERE id = ?1",
        params![id.as_str(), machine, session, at(minute).to_string()],
    )
    .unwrap();
}

fn create_build(conn: &mut Connection, title: &str, path: &str) -> TicketId {
    create_ticket(
        conn,
        TicketFields {
            title: Some(title.to_owned()),
            body: Some(format!("Edit `{path}`")),
            ..TicketFields::default()
        },
        None,
    )
}

fn impose_freeze(conn: &Connection, ticket: TicketId, allowed: Vec<Allowance>) {
    emergency::impose(
        conn,
        &Emergency {
            ticket,
            session: "ignite-upkeep".parse().unwrap(),
            machine: "hub".parse().unwrap(),
            declared_at: at(0),
            renewed_at: at(0),
            scope: EmergencyScope::Landings,
            allowed,
            until_master_holds: None,
        },
    )
    .unwrap();
}

#[test]
fn a_regression_waiting_fifteen_minutes_sheds_newest_unlandable_build_and_reports_it() {
    let mut conn = hub::open_in_memory().unwrap();
    let mut upkeep = Upkeep::new(None).unwrap();
    machine(&conn, "m-cygnus", Os::Linux);

    let freeze_id = create_ticket(
        &mut conn,
        TicketFields {
            title: Some("Freeze recovery".to_owned()),
            labels: Some(vec!["justiciar".to_owned()]),
            ..TicketFields::default()
        },
        None,
    );
    let reg_id = create_ticket(
        &mut conn,
        TicketFields {
            title: Some("Fix failing regression".to_owned()),
            labels: Some(vec!["regression".to_owned()]),
            body: Some("Edit `app/src/main.rs`".to_owned()),
            ..TicketFields::default()
        },
        None,
    );
    conn.execute(
        "INSERT INTO regressions (check_name, ticket, first_bad, last_good, state)
         VALUES ('unit:one', ?1, 'bbbb', 'aaaa', 'open')",
        [reg_id.as_str()],
    )
    .unwrap();
    let old_build = create_build(&mut conn, "Old P2 build", "app/src/old.rs");
    let new_build = create_build(&mut conn, "New P2 build", "app/src/new.rs");
    let allowed_build = create_build(&mut conn, "Allowed build", "app/src/allowed.rs");

    claim_on(&conn, &old_build, "m-cygnus", "cli-1", 1);
    claim_on(&conn, &new_build, "m-cygnus", "cli-2", 2);
    // Claimed newest, but explicitly allowed to land under the freeze so it must not be shed.
    claim_on(&conn, &allowed_build, "m-cygnus", "cli-3", 3);

    impose_freeze(
        &conn,
        freeze_id,
        vec![
            Allowance {
                ticket: reg_id.clone(),
                verb: None,
            },
            Allowance {
                ticket: allowed_build,
                verb: Some("land".to_owned()),
            },
        ],
    );

    let waiting = MachineSnapshot {
        next_ticket: Some(reg_id.clone()),
        start_block: Some(StartBlock::Trees),
        start_reason: Some(format!(
            "{reg_id} {BUILD_SLOT_WAIT} on m-cygnus: no slot available to tickets (3 configured)"
        )),
        idle_workers: 1,
        ready_tickets: 1,
        ..healthy()
    };

    record(&conn, "m-cygnus", 0..=14, waiting.clone());
    upkeep.pass(&mut conn, at(14)).unwrap();
    assert!(shed::take(&conn, "m-cygnus").unwrap().is_none());
    assert!(
        tickets::comments(&conn, reg_id.as_str())
            .unwrap()
            .is_empty()
    );

    record(&conn, "m-cygnus", 15..=15, waiting.clone());
    upkeep.pass(&mut conn, at(15)).unwrap();
    let order = shed::take(&conn, "m-cygnus")
        .unwrap()
        .expect("stall shed should queue a shed order at 15 minutes");
    assert_eq!(order.machine, "m-cygnus");
    assert_eq!(order.to, Some(2));
    assert!(order.by.contains(reg_id.as_str()), "{order:?}");

    let comments = tickets::comments(&conn, reg_id.as_str()).unwrap();
    assert_eq!(comments.len(), 1, "{comments:?}");
    assert!(
        comments[0].text.contains(new_build.as_str()),
        "{}",
        comments[0].text
    );
    assert!(
        comments[0].text.contains("m-cygnus"),
        "{}",
        comments[0].text
    );

    // Repeating upkeep within the 15-minute cooldown does not double-order or double-comment.
    record(&conn, "m-cygnus", 16..=16, waiting);
    upkeep.pass(&mut conn, at(16)).unwrap();
    assert!(shed::take(&conn, "m-cygnus").unwrap().is_none());
    assert_eq!(tickets::comments(&conn, reg_id.as_str()).unwrap().len(), 1);
}

#[test]
fn a_top_epic_p0_waiting_fifteen_minutes_over_the_limit_triggers_a_shed() {
    let mut conn = hub::open_in_memory().unwrap();
    let mut upkeep = Upkeep::new(None).unwrap();
    machine(&conn, "m-jarvis", Os::Macos);

    let epic = create_ticket(
        &mut conn,
        TicketFields {
            title: Some("Top epic".to_owned()),
            ticket_type: Some(TicketType::Epic),
            workers: Some(Some(1000)),
            ..TicketFields::default()
        },
        None,
    );
    let top_p0 = create_ticket(
        &mut conn,
        TicketFields {
            title: Some("Top epic P0".to_owned()),
            priority: Some(0),
            body: Some("Edit `app/src/p0.rs`".to_owned()),
            ..TicketFields::default()
        },
        Some(epic.as_str()),
    );
    let incident = create_ticket(
        &mut conn,
        TicketFields {
            title: Some("Active incident".to_owned()),
            labels: Some(vec!["incident".to_owned()]),
            body: Some("Edit `app/src/inc.rs`".to_owned()),
            ..TicketFields::default()
        },
        None,
    );
    let ordinary = create_ticket(
        &mut conn,
        TicketFields {
            title: Some("Ordinary build".to_owned()),
            body: Some("Edit `app/src/ord.rs`".to_owned()),
            ..TicketFields::default()
        },
        None,
    );
    claim_on(&conn, &incident, "m-jarvis", "cli-1", 1);
    claim_on(&conn, &ordinary, "m-jarvis", "cli-2", 2);

    let waiting = MachineSnapshot {
        next_ticket: Some(top_p0.clone()),
        start_block: Some(StartBlock::Pacing),
        start_reason: Some(format!(
            "{top_p0} {BUILD_LIMIT_WAIT} on m-jarvis: 2 build tickets held, limit 1"
        )),
        idle_workers: 1,
        ready_tickets: 1,
        ..healthy()
    };
    record(&conn, "m-jarvis", 0..=15, waiting);
    upkeep.pass(&mut conn, at(15)).unwrap();

    let order = shed::take(&conn, "m-jarvis")
        .unwrap()
        .expect("top-epic P0 should trigger a shed after 15 minutes while master is held back");
    assert_eq!(order.to, Some(1));
    let comments = tickets::comments(&conn, top_p0.as_str()).unwrap();
    assert_eq!(comments.len(), 1, "{comments:?}");
    assert!(
        comments[0].text.contains(ordinary.as_str()),
        "{}",
        comments[0].text
    );
}

#[test]
fn native_sweep_alert_skips_cloud_during_quota_hold_and_auto_closes_when_recovered() {
    use ignite_core::ids::Commit;
    use ignite_core::tipround::native::{Coverage, Request, Schedule};
    use ignite_store::hub::tip_coverage::native as native_coverage;

    let mut conn = hub::open_in_memory().unwrap();
    let mut upkeep = Upkeep::new(None).unwrap();
    let start = at(0);
    let schedule = Schedule {
        family: "oracle".into(),
        platform: Os::Linux,
        host: Some("cloud".into()),
        hours: 24,
        cloud: true,
        reserved: false,
    };
    let coverage = Coverage::new(schedule, start);
    conn.execute(
        "INSERT INTO native_coverage(family,platform,active,snapshot) VALUES ('oracle','linux',1,?1)",
        [serde_json::to_string(&coverage).unwrap()],
    )
    .unwrap();

    // 25 hours later, with cloud off (no capacity), no P0 native-sweep alert is filed.
    let overdue = start.plus_seconds(25. * 3600.);
    let report = upkeep.pass(&mut conn, overdue).unwrap();
    assert!(
        report.tickets_filed.is_empty(),
        "{:?}",
        report.tickets_filed
    );

    // Enable cloud with no usage hold: the overdue cloud sweep files a P0 alert.
    let fleet = ignite_core::fleet::FleetSettings {
        cloud: Some(ignite_core::fleet::CloudPolicy {
            enabled: true,
            max_sessions: 2,
            codex_sessions: 0,
        }),
        ..ignite_core::fleet::FleetSettings::default()
    };
    conn.execute(
        "INSERT OR REPLACE INTO meta(key,value) VALUES ('fleet',?1)",
        [serde_json::to_string(&fleet).unwrap()],
    )
    .unwrap();
    let report = upkeep.pass(&mut conn, overdue).unwrap();
    assert_eq!(report.tickets_filed.len(), 1, "{:?}", report.tickets_filed);
    let ticket_id = &report.tickets_filed[0];

    // Once the cloud sweep completes and advances `due`, upkeep auto-closes the ticket.
    let master = Commit::new("a".repeat(40)).unwrap();
    let expires = overdue.plus_seconds(9. * 3600.);
    let job = native_coverage::claim_cloud(&conn, "oracle", &master, expires, overdue)
        .unwrap()
        .unwrap();
    native_coverage::report_cloud(
        &conn,
        &Request::Report {
            family: "oracle".into(),
            platform: Os::Linux,
            target: master,
            attempt: job.attempt,
            passed: 1,
            total: 1,
            failed: None,
            incomplete: None,
            failures: Vec::new(),
            missing_manifest: false,
        },
        overdue.plus_seconds(60.0),
    )
    .unwrap();
    upkeep.pass(&mut conn, overdue.plus_seconds(120.0)).unwrap();
    let row = tickets::load(&conn, ticket_id).unwrap().unwrap();
    assert_eq!(row.status, ignite_core::protocol::tickets::Status::Closed);
}

#[test]
fn urgent_nightly_audit_waiting_at_limit_sheds_newest_p2_build() {
    let mut conn = hub::open_in_memory().unwrap();
    let mut upkeep = Upkeep::new(None).unwrap();
    machine(&conn, "m-cygnus", Os::Linux);

    let audit_id = create_ticket(
        &mut conn,
        TicketFields {
            title: Some("Run the nightly full matrix".to_owned()),
            labels: Some(vec!["tier:light".to_owned(), "audit".to_owned()]),
            allocation: Some(Some(1000)),
            metadata: Some(
                [(
                    "nightly_audit".to_owned(),
                    serde_json::json!({
                        "commit": "a".repeat(40),
                        "family": "full",
                        "night": "2026-12-14"
                    }),
                )]
                .into(),
            ),
            ..TicketFields::default()
        },
        None,
    );
    // 7200 CPU s -> 1800 s (30 min) expected on 4 cores; + 1 h = 90 min before expiry (at 540 min).
    conn.execute(
        "INSERT INTO audit_nights(night, family, commit_sha, expires, limit_s, spent_s, matrix, ticket)
         VALUES ('2026-12-14', 'full', ?1, ?2, 7200.0, 0.0, 1, ?3)",
        params!["a".repeat(40), at(540).to_string(), audit_id.as_str()],
    )
    .unwrap();

    let old_build = create_build(&mut conn, "Old P2 build", "app/src/old.rs");
    let new_build = create_build(&mut conn, "New P2 build", "app/src/new.rs");
    claim_on(&conn, &old_build, "m-cygnus", "cli-1", 400);
    claim_on(&conn, &new_build, "m-cygnus", "cli-2", 401);

    let waiting = MachineSnapshot {
        next_ticket: Some(audit_id.clone()),
        start_block: Some(StartBlock::Trees),
        start_reason: Some(format!(
            "{audit_id} {BUILD_LIMIT_WAIT} on m-cygnus: 2 build tickets held, limit 2"
        )),
        idle_workers: 1,
        ready_tickets: 1,
        ..healthy()
    };

    // 120 minutes before expiry (> 90 min): does not shed yet.
    record(&conn, "m-cygnus", 420..=420, waiting.clone());
    upkeep.pass(&mut conn, at(420)).unwrap();
    assert!(shed::take(&conn, "m-cygnus").unwrap().is_none());

    // 85 minutes before expiry (< 90 min): sheds the newest P2 build ticket.
    record(&conn, "m-cygnus", 455..=455, waiting);
    upkeep.pass(&mut conn, at(455)).unwrap();
    let order = shed::take(&conn, "m-cygnus")
        .unwrap()
        .expect("urgent nightly audit should shed a build ticket");
    assert_eq!(order.to, Some(1));
    assert!(
        tickets::comments(&conn, audit_id.as_str())
            .unwrap()
            .iter()
            .any(|c| c.text.contains(&format!("shed {new_build}"))),
        "expected shed comment on {audit_id}"
    );
}

#[test]
fn fresh_verification_stops_a_shed_from_an_old_snapshot_until_progress_expires() {
    use crate::upkeep::incidents::escalation_tests::fixture::{pass_check, replacement};
    let (mut conn, id) = replacement(at(0), "cccc");
    let mut upkeep = Upkeep::new(None).unwrap();
    machine(&conn, "m-1", Os::Linux);
    let freeze = create_ticket(
        &mut conn,
        TicketFields {
            title: Some("Freeze recovery".into()),
            labels: Some(vec!["justiciar".into()]),
            ..TicketFields::default()
        },
        None,
    );
    impose_freeze(
        &conn,
        freeze.clone(),
        vec![Allowance {
            ticket: id.parse().unwrap(),
            verb: None,
        }],
    );
    let victim = create_build(&mut conn, "Product work", "app/src/product.rs");
    claim_on(&conn, &victim, "m-1", "cli-1", 1);
    let waiting = MachineSnapshot {
        next_ticket: Some(id.parse().unwrap()),
        start_block: Some(StartBlock::Trees),
        start_reason: Some(format!(
            "{id} {BUILD_SLOT_WAIT} on m-1: no slot available to tickets (1 configured)"
        )),
        idle_workers: 1,
        ready_tickets: 1,
        ..healthy()
    };
    pass_check(&conn, "dddd", "unit:socket", "linux", at(29));
    record(&conn, "m-1", 30..=45, waiting.clone());
    upkeep.pass(&mut conn, at(45)).unwrap();
    assert!(shed::take(&conn, "m-1").unwrap().is_none());
    assert_eq!(
        emergency::in_force(&conn, at(45)).unwrap().unwrap().ticket,
        freeze
    );
    // Heartbeats still arrive, but there is no new result for thirty minutes.
    record(&conn, "m-1", 46..=59, waiting);
    upkeep.pass(&mut conn, at(59)).unwrap();
    assert!(shed::take(&conn, "m-1").unwrap().unwrap().by.contains(&id));
}

mod native {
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
        };
        conn.execute(
            "INSERT INTO native_coverage VALUES('frames','macos',1,?1)",
            [serde_json::to_string(&Coverage::new(schedule, at(0))).unwrap()],
        )
        .unwrap();
        conn
    }

    fn report(conn: &mut Connection, master: &str, minute: u32, outcome: Option<bool>) -> Request {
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
            total: u32::from(outcome.is_some()),
            failed: failure.as_ref().map(|f| f.key.check.clone()),
            failures: failure.into_iter().collect(),
            incomplete: outcome.is_none().then(|| "transport unavailable".into()),
            missing_manifest: false,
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
}
