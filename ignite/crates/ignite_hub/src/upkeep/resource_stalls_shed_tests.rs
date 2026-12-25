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

/// A ticket of the given priority and labels, at the top level or under `parent`.
fn create_ranked(
    conn: &mut Connection,
    title: &str,
    priority: u8,
    labels: &[&str],
    parent: Option<&str>,
) -> TicketId {
    create_ticket(
        conn,
        TicketFields {
            title: Some(title.to_owned()),
            priority: Some(priority),
            labels: Some(labels.iter().map(|&label| label.to_owned()).collect()),
            body: Some(format!("Edit `app/src/{}.rs`", title.replace(' ', "_"))),
            ..TicketFields::default()
        },
        parent,
    )
}

/// Records `waiting` as held at the build-ticket limit for fifteen minutes and returns the
/// tickets the resulting shed order may take back, if upkeep gave one.
fn shed_after_fifteen_minutes(conn: &mut Connection, waiting: &TicketId) -> Option<Vec<TicketId>> {
    let snapshot = MachineSnapshot {
        next_ticket: Some(waiting.clone()),
        start_block: Some(StartBlock::Pacing),
        start_reason: Some(format!(
            "{waiting} {BUILD_LIMIT_WAIT} on m-jarvis: 2 build tickets held, limit 1"
        )),
        idle_workers: 1,
        ready_tickets: 1,
        ..healthy()
    };
    record(conn, "m-jarvis", 0..=15, snapshot);
    Upkeep::new(None).unwrap().pass(conn, at(15)).unwrap();
    shed::take(conn, "m-jarvis")
        .unwrap()
        .map(|order| order.only)
}

/// A failing regression, so that `master` is held back.
fn regression(conn: &mut Connection) -> TicketId {
    let id = create_ranked(conn, "Fix regression", 0, &["regression"], None);
    conn.execute(
        "INSERT INTO regressions (check_name, ticket, first_bad, last_good, state)
         VALUES ('unit:one', ?1, 'bbbb', 'aaaa', 'open')",
        [id.as_str()],
    )
    .unwrap();
    id
}

#[test]
fn a_top_epic_p0_waits_for_a_slot_while_master_is_held_back() {
    let mut conn = hub::open_in_memory().unwrap();
    machine(&conn, "m-jarvis", Os::Macos);
    regression(&mut conn);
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
    let top_p0 = create_ranked(&mut conn, "Top epic P0", 0, &[], Some(epic.as_str()));
    let ordinary = create_ranked(&mut conn, "Ordinary", 2, &[], None);
    claim_on(&conn, &ordinary, "m-jarvis", "cli-1", 1);

    assert_eq!(shed_after_fifteen_minutes(&mut conn, &top_p0), None);
    assert!(
        tickets::comments(&conn, top_p0.as_str())
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_regression_takes_back_no_p0_ticket() {
    let mut conn = hub::open_in_memory().unwrap();
    machine(&conn, "m-jarvis", Os::Macos);
    let waiting = regression(&mut conn);
    let ordinary = create_ranked(&mut conn, "Ordinary", 2, &[], None);
    let urgent = create_ranked(&mut conn, "Newer P0", 0, &[], None);
    claim_on(&conn, &ordinary, "m-jarvis", "cli-1", 1);
    claim_on(&conn, &urgent, "m-jarvis", "cli-2", 2);

    assert_eq!(
        shed_after_fifteen_minutes(&mut conn, &waiting),
        Some(vec![ordinary])
    );
}

#[test]
fn a_regression_orders_nothing_when_only_p0_tickets_are_held() {
    let mut conn = hub::open_in_memory().unwrap();
    machine(&conn, "m-jarvis", Os::Macos);
    let waiting = regression(&mut conn);
    let urgent = create_ranked(&mut conn, "Held P0", 0, &[], None);
    claim_on(&conn, &urgent, "m-jarvis", "cli-1", 1);

    assert_eq!(shed_after_fifteen_minutes(&mut conn, &waiting), None);
}

#[test]
fn a_justiciar_and_an_incident_take_back_a_p0_ticket_but_never_a_master_blocker() {
    for label in ["justiciar", "incident"] {
        let mut conn = hub::open_in_memory().unwrap();
        machine(&conn, "m-jarvis", Os::Macos);
        let urgent = create_ranked(&mut conn, "Held P0", 0, &[], None);
        let blocker = regression(&mut conn);
        claim_on(&conn, &urgent, "m-jarvis", "cli-1", 1);
        claim_on(&conn, &blocker, "m-jarvis", "cli-2", 2);
        let waiting = create_ranked(&mut conn, "Waiting", 0, &[label], None);

        assert_eq!(
            shed_after_fifteen_minutes(&mut conn, &waiting),
            Some(vec![urgent]),
            "{label}"
        );
    }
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
        cpu_minutes: None,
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
            found: 0,
            total: 1,
            failed: None,
            incomplete: None,
            failures: Vec::new(),
            blocked: None,
            missing_manifest: false,
            stopped: false,
            repaired: false,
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

#[path = "resource_stalls_shed_native_tests.rs"]
mod native;

#[path = "resource_stalls_shed_train_tests.rs"]
mod train;
