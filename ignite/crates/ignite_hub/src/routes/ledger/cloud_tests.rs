//! The cloud part against a seeded hub: which landings it lists, how it bounds each gate, and
//! what it prints for a landing from before the container's peaks were sent.

use rusqlite::{Connection, params};
use serde_json::{Value, json};

use ignite_core::protocol::Class;
use ignite_core::protocol::hub::{DiskObservation, LAND_REFUSAL, LandRefusal, PackTaken, Record};
use ignite_core::protocol::tickets::{BatchRequest, Operation};
use ignite_core::time::Timestamp;
use ignite_store::hub::{self, batch, container_failures, records, tickets};

use super::super::refusals::REFUSALS_SQL;
use super::{LANDED_SQL, RECORDS_SQL};
use crate::auth::Writer;
use crate::routes::{Request, dispatch};

const NOW: &str = "2026-11-17T20:00:00.000Z";
const GB: u64 = 1 << 30;
const CLOUD: (&str, &str) = ("cloud-cse_1", "cse_1");
const PREVIOUS_CLOUD: (&str, &str) = ("cloud-cse_old", "cse_old");
const LANDING_CLOUD: (&str, &str) = ("cloud-cse_new", "cse_new");
const RECLAIMED_CLOUD: (&str, &str) = ("cloud-cse_repeat", "cse_repeat");
const FLEET: (&str, &str) = ("cygnus", "cli-cygnus");

fn ticket(conn: &Connection, id: &str, landed_at: Option<&str>) {
    conn.execute(
        "INSERT INTO tickets (id, title, type, status, created_at, updated_at, created_by,
                              version, landed_at)
         VALUES (?1, 'A title', 'task', 'open', '2026-11-16T08:00:00Z',
                 '2026-11-17T08:00:00Z', 'seed', 1, ?2)",
        params![id, landed_at],
    )
    .unwrap();
}

fn landed_by(
    conn: &mut Connection,
    id: &str,
    worker: (&str, &str),
    claimed_at: &str,
    landed_at: &str,
) {
    ticket(conn, id, None);
    claim(conn, id, worker, claimed_at);
    land(conn, id, worker, landed_at);
}

fn post(conn: &mut Connection, path: &str, body: &Value, at: &str) {
    let request = Request {
        method: "POST".into(),
        path: path.into(),
        query: Vec::new(),
        writer: Some(Writer {
            machine: body["machine"].as_str().unwrap().parse().unwrap(),
            actor: "test".into(),
        }),
        body: serde_json::to_vec(body).unwrap(),
        headers: Vec::new(),
    };
    let reply = dispatch::handle(conn, &request, at.parse().unwrap(), &[]).unwrap();
    assert_eq!(
        reply.status,
        200,
        "{path}: {}",
        String::from_utf8_lossy(&reply.body)
    );
}

fn claim(conn: &mut Connection, id: &str, (machine, session): (&str, &str), at: &str) {
    post(
        conn,
        "/claims",
        &json!({
            "ticket": id, "machine": machine, "session": session, "tree": "tree-01",
        }),
        at,
    );
}

fn land(conn: &mut Connection, id: &str, (machine, session): (&str, &str), at: &str) {
    post(
        conn,
        "/landed",
        &json!({
            "ticket": id, "machine": machine, "session": session,
            "work": { "commits": ["3a9e4c1"], "files": ["src/a.rs"], "note": "done" },
        }),
        at,
    );
}

fn release(conn: &mut Connection, id: &str, (machine, session): (&str, &str), at: &str) {
    post(
        conn,
        "/release",
        &json!({
            "ticket": id, "machine": machine, "session": session, "reason": "given back",
        }),
        at,
    );
    let released = tickets::load(conn, id).unwrap().unwrap();
    assert!(released.machine.is_none());
    assert!(released.session.is_none());
    assert!(released.claimed_at.is_none());
}

fn reopen(conn: &mut Connection, id: &str, at: &str) {
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops: vec![Operation::Reopen { id: id.to_owned() }],
    };
    let outcome = batch::apply(conn, &request, "operator", "m-1", at.parse().unwrap()).unwrap();
    assert!(matches!(outcome, batch::BatchOutcome::Applied(_)));
}

/// A record of `machine` under `ticket`, stamped `at` (minutes past 18:00 UTC).
fn record(machine: &str, ticket: &str, verb: &str, family: &str, at: f64) -> Record {
    Record {
        machine: machine.parse().unwrap(),
        ticket: Some(ticket.parse().unwrap()),
        session: None,
        tree: None,
        verb: verb.into(),
        class: Class::Land,
        family: Some(family.into()),
        queued_s: 0.0,
        wall_s: 0.0,
        cpu_s: 0.0,
        instructions: None,
        peak_mb: 0,
        outcome: None,
        commit: None,
        ignite: "d97ed0e".into(),
        at: Timestamp::parse("2026-11-17T18:00:00Z")
            .unwrap()
            .plus_seconds(at * 60.0),
        bytes_freed: None,
        operation_id: None,
        build_reason: None,
        build_for: None,
        base: None,
        disk: None,
        waiting_for: None,
        refusal: None,
        compile_units: Vec::new(),
    }
}

fn command(ticket: &str, verb: &str, at: f64, wall_min: f64, queued_min: f64) -> Record {
    Record {
        wall_s: wall_min * 60.0,
        queued_s: queued_min * 60.0,
        ..record("cloud-cse_1", ticket, verb, "engine", at)
    }
}

/// The record a verb sends as it ends; `wall_min` zero for one from before it sent its time.
fn verb_end(ticket: &str, verb: &str, at: f64, wall_min: f64, disk: DiskObservation) -> Record {
    Record {
        wall_s: wall_min * 60.0,
        disk: Some(disk),
        ..record("cloud-cse_1", ticket, "disk-sample", verb, at)
    }
}

fn old_disk() -> DiskObservation {
    DiskObservation::Progress {
        min_free_bytes: Some(30 * GB),
        total_bytes: None,
        packs: None,
    }
}

fn cloud(conn: &Connection, hours: f64) -> Value {
    let reply = super::super::cloud_ledger(conn, hours, Timestamp::parse(NOW).unwrap());
    assert_eq!(reply["parts"].as_array().unwrap().len(), 2);
    reply["parts"][0].clone()
}

fn refusal(reason: &str, at: f64, checks: &[&str], fails_at_base: &[&str]) -> Record {
    let names = |checks: &[&str]| checks.iter().map(|&check| check.to_owned()).collect();
    Record {
        refusal: Some(LandRefusal {
            checks: names(checks),
            fails_at_base: names(fails_at_base),
        }),
        ..record("m-1", "T1", LAND_REFUSAL, reason, at)
    }
}

#[test]
fn refusals_are_counted_by_reason_and_by_the_family_that_refused() {
    let mut conn = hub::open_in_memory().unwrap();
    let refused = vec![
        refusal("failed-checks", 10.0, &["unit:a", "unit:b", "engine"], &[]),
        refusal("failed-checks", 20.0, &["unit:a", "ui:x"], &["ui:x"]),
        refusal("broken-base", 30.0, &["unit:a"], &["unit:a"]),
        refusal("cut-off", 40.0, &[], &[]),
        // Before the period, and a command that is not a refusal.
        refusal("conflict", -1500.0, &["unit:a"], &[]),
        command("T1", "land", 50.0, 1.0, 0.0),
    ];
    records::insert(&mut conn, &refused).unwrap();

    let reply = super::super::cloud_ledger(&conn, 24.0, Timestamp::parse(NOW).unwrap());
    let part = &reply["parts"][1];

    assert_eq!(part["name"], "refusals");
    assert_eq!(
        part["lines"],
        json!([
            "4 refusals",
            "    2  failed-checks",
            "    1  broken-base",
            "    1  cut-off",
            "families that refused the most landings:",
            "    3  unit, 1 of them only for checks that also fail at the base",
            "    1  engine, 0 of them only for checks that also fail at the base",
            "    1  ui, 1 of them only for checks that also fail at the base",
        ])
    );
}

#[test]
fn the_refusals_query_uses_the_index_of_refusals() {
    let conn = hub::open_in_memory().unwrap();
    let plan: String = conn
        .query_row(
            &format!("EXPLAIN QUERY PLAN {REFUSALS_SQL}"),
            params![NOW, "-24 hours"],
            |row| row.get(3),
        )
        .unwrap();
    assert!(plan.contains("records_land_refusals"), "{plan}");
}

#[test]
fn each_cloud_landing_shows_its_gate_split_peaks_and_container_failures() {
    let mut conn = hub::open_in_memory().unwrap();
    // A landing after this change: an earlier `ignite check` and its build stay out of the gate,
    // which ran from 18:50 to 19:40.
    landed_by(
        &mut conn,
        "T1",
        CLOUD,
        "2026-11-17T18:00:00Z",
        "2026-11-17T19:41:00Z",
    );
    let pack = PackTaken {
        commit: "8c1f2ab9".to_owned(),
        behind: 3,
        bytes: 4 * GB,
        refresh: false,
        omitted: Vec::new(),
    };
    let new = vec![
        command("T1", "build", 5.0, 30.0, 0.0),
        verb_end("T1", "check", 10.0, 10.0, old_disk()),
        command("T1", "build", 70.0, 20.0, 1.0),
        command("T1", "land", 95.0, 15.0, 2.0),
        command("T1", "land", 96.0, 10.0, 0.5),
        Record {
            peak_mb: 9 * 1024,
            ..verb_end(
                "T1",
                "land",
                100.0,
                50.0,
                DiskObservation::Progress {
                    min_free_bytes: Some(20 * GB),
                    total_bytes: Some(100 * GB),
                    packs: Some(vec![pack]),
                },
            )
        },
    ];
    records::insert(&mut conn, &new).unwrap();
    let failure = container_failures::ContainerFailure {
        check: "ui:overlap".to_owned(),
        commit: "8c1f2ab9".to_owned(),
    };
    let at = Timestamp::parse("2026-11-17T19:30:00Z").unwrap();
    container_failures::record(&conn, "T1", "cse_1", &failure, at).unwrap();

    // A landing from before: its gate runs from the session's previous verb to the landing.
    landed_by(
        &mut conn,
        "T2",
        CLOUD,
        "2026-11-17T18:00:00Z",
        "2026-11-17T19:00:00Z",
    );
    let old = vec![
        verb_end("T2", "check", 0.0, 0.0, old_disk()),
        command("T2", "build", 20.0, 12.0, 0.0),
        verb_end("T2", "land", 40.0, 0.0, old_disk()),
    ];
    records::insert(&mut conn, &old).unwrap();

    // Cloud records alone do not identify who landed T3. T4 landed before the period.
    ticket(&conn, "T3", Some("2026-11-17T19:00:00Z"));
    landed_by(
        &mut conn,
        "T4",
        CLOUD,
        "2026-11-16T16:00:00Z",
        "2026-11-16T19:00:00Z",
    );
    let others = vec![
        verb_end("T3", "land", 61.0, 10.0, old_disk()),
        command("T4", "build", -1500.0, 5.0, 0.0),
    ];
    records::insert(&mut conn, &others).unwrap();

    let part = cloud(&conn, 24.0);
    assert_eq!(part["name"], "cloud");
    assert_eq!(
        part["lines"],
        json!([
            "T2       claude landed Tue Nov 17 11:00 AM  gate not recorded  building 12.0 min, testing \
             0.0 min, queued for cores 0.0 min  peak disk not recorded, memory not recorded  \
             fresh pack not recorded  failed only in the container: none",
            "T1       claude landed Tue Nov 17 11:41 AM  gate 50.0 min  building 20.0 min, testing \
             25.0 min, queued for cores 3.5 min  peak disk 80.0 GB, memory 9.0 GB  fresh pack \
             8c1f2ab (start, 3 behind)  failed only in the container: ui:overlap",
            "2 cloud landings, median gate 50.0 min over the 1 with gate time recorded",
        ])
    );
    assert_eq!(part["data"]["median_gate_s"], json!(3000.0));
    assert_eq!(
        part["data"]["landings"][1]["peak_disk_bytes"],
        json!(80 * GB)
    );
}

#[test]
fn a_period_without_cloud_landings_says_so() {
    let conn = hub::open_in_memory().unwrap();
    let part = cloud(&conn, 24.0);
    assert_eq!(
        part["lines"],
        json!(["0 cloud landings, median gate not recorded: none has its gate time"])
    );
}

/// The ledger reads each landing's cloud records through the ticket index, never the whole
/// `records` table.
#[test]
fn the_records_query_uses_the_ticket_index() {
    let conn = hub::open_in_memory().unwrap();
    let mut statement = conn
        .prepare(&format!("EXPLAIN QUERY PLAN {RECORDS_SQL}"))
        .unwrap();
    let details: Vec<String> = statement
        .query_map(
            params![
                "T1",
                "cse_1",
                "2026-11-17T18:00:00Z",
                "2026-11-17T20:00:00Z",
                None::<String>,
            ],
            |row| row.get::<_, String>(3),
        )
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert!(
        details.iter().any(|d| d.contains("records_ticket")),
        "{details:?}"
    );
    assert!(
        !details.iter().any(|d| d.starts_with("SCAN")),
        "{details:?}"
    );
}

#[test]
fn the_landing_query_looks_up_history_by_ticket() {
    let conn = hub::open_in_memory().unwrap();
    let mut statement = conn
        .prepare(&format!("EXPLAIN QUERY PLAN {LANDED_SQL}"))
        .unwrap();
    let details: Vec<String> = statement
        .query_map(params![NOW, "-24 hours"], |row| row.get(3))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert!(
        details
            .iter()
            .any(|d| d.contains("SEARCH h USING PRIMARY KEY (ticket=?")),
        "{details:?}"
    );
    assert!(
        details
            .iter()
            .filter(|d| d.starts_with("SCAN "))
            .all(|d| d == "SCAN t"),
        "{details:?}"
    );
}

#[test]
fn a_fleet_landing_after_a_cloud_attempt_is_excluded() {
    let mut conn = hub::open_in_memory().unwrap();
    // T5 had an earlier cloud attempt (54.3 min gate + container failure), then a fleet machine
    // (`cygnus`) claimed and landed it.
    ticket(&conn, "T5", None);
    claim(&mut conn, "T5", PREVIOUS_CLOUD, "2026-11-17T18:00:00Z");
    release(&mut conn, "T5", PREVIOUS_CLOUD, "2026-11-17T19:10:00Z");
    claim(&mut conn, "T5", FLEET, "2026-11-17T19:30:00Z");
    land(&mut conn, "T5", FLEET, "2026-11-17T19:50:00Z");
    let prior_cloud = vec![
        Record {
            machine: "cloud-cse_old".parse().unwrap(),
            session: Some("cse_old".parse().unwrap()),
            ..command("T5", "build", 10.0, 20.0, 0.0)
        },
        Record {
            machine: "cloud-cse_old".parse().unwrap(),
            session: Some("cse_old".parse().unwrap()),
            peak_mb: 8 * 1024,
            ..verb_end("T5", "land", 64.3, 54.3, old_disk())
        },
        Record {
            session: Some("cli-cygnus".parse().unwrap()),
            wall_s: 600.0,
            ..record("cygnus", "T5", "land", "engine", 105.0)
        },
    ];
    records::insert(&mut conn, &prior_cloud).unwrap();
    container_failures::record(
        &conn,
        "T5",
        "cse_old",
        &container_failures::ContainerFailure {
            check: "ui:old".to_owned(),
            commit: "1111111".to_owned(),
        },
        Timestamp::parse("2026-11-17T18:50:00Z").unwrap(),
    )
    .unwrap();

    let part = cloud(&conn, 24.0);
    assert_eq!(
        part["lines"],
        json!(["0 cloud landings, median gate not recorded: none has its gate time"])
    );
    assert_eq!(part["data"]["landings"], json!([]));
    assert_eq!(part["data"]["median_gate_s"], json!(null));

    reopen(&mut conn, "T5", "2026-11-17T19:51:00Z");
    claim(&mut conn, "T5", FLEET, "2026-11-17T19:53:00Z");
    assert_eq!(cloud(&conn, 24.0), part);
    release(&mut conn, "T5", FLEET, "2026-11-17T19:57:00Z");
    assert_eq!(cloud(&conn, 24.0), part);
}

fn as_cloud(session: &str, mut inner: Record) -> Record {
    inner.machine = format!("cloud-{session}").parse().unwrap();
    inner.session = Some(session.parse().unwrap());
    inner
}

#[test]
fn a_cloud_landing_after_an_earlier_cloud_session_scopes_to_the_landing_claim() {
    let mut conn = hub::open_in_memory().unwrap();
    let base = Timestamp::parse("2026-11-17T18:00:00Z").unwrap();

    // T6: an earlier cloud session (`cse_old`) failed/released, then `cse_new` claimed and landed.
    ticket(&conn, "T6", None);
    claim(&mut conn, "T6", PREVIOUS_CLOUD, "2026-11-17T18:00:00Z");
    release(&mut conn, "T6", PREVIOUS_CLOUD, "2026-11-17T18:55:00Z");
    claim(&mut conn, "T6", LANDING_CLOUD, "2026-11-17T19:00:00Z");
    land(&mut conn, "T6", LANDING_CLOUD, "2026-11-17T19:30:00Z");
    let t6_records = vec![
        as_cloud("cse_old", command("T6", "build", 5.0, 30.0, 0.0)),
        Record {
            peak_mb: 12 * 1024,
            ..as_cloud(
                "cse_old",
                verb_end(
                    "T6",
                    "land",
                    50.0,
                    60.0,
                    DiskObservation::Progress {
                        min_free_bytes: Some(10 * GB),
                        total_bytes: Some(100 * GB),
                        packs: Some(Vec::new()),
                    },
                ),
            )
        },
        as_cloud("cse_new", command("T6", "build", 67.0, 10.0, 0.0)),
        as_cloud("cse_new", command("T6", "land", 75.0, 15.0, 0.0)),
        Record {
            peak_mb: 5 * 1024,
            ..as_cloud(
                "cse_new",
                verb_end(
                    "T6",
                    "land",
                    91.0,
                    25.0,
                    DiskObservation::Progress {
                        min_free_bytes: Some(60 * GB),
                        total_bytes: Some(100 * GB),
                        packs: Some(vec![PackTaken {
                            commit: "22222228".to_owned(),
                            behind: 2,
                            bytes: 4 * GB,
                            refresh: true,
                            omitted: vec!["client/target".to_owned()],
                        }]),
                    },
                ),
            )
        },
    ];
    records::insert(&mut conn, &t6_records).unwrap();
    for (session, check, commit, mins) in [
        ("cse_old", "ui:old", "1111111", 20.0),
        ("cse_new", "ui:new", "2222222", 80.0),
    ] {
        container_failures::record(
            &conn,
            "T6",
            session,
            &container_failures::ContainerFailure {
                check: check.to_owned(),
                commit: commit.to_owned(),
            },
            base.plus_seconds(mins * 60.0),
        )
        .unwrap();
    }

    let part = cloud(&conn, 24.0);
    assert_eq!(
        part["lines"],
        json!([
            "T6       claude landed Tue Nov 17 11:30 AM  gate 25.0 min  building 10.0 min, testing \
             15.0 min, queued for cores 0.0 min  peak disk 40.0 GB, memory 5.0 GB  fresh pack \
             2222222 (refresh, 2 behind, without client/target)  failed only in the container: ui:new",
            "1 cloud landings, median gate 25.0 min over the 1 with gate time recorded",
        ])
    );
    assert_eq!(part["data"]["median_gate_s"], json!(1500.0));
    assert_eq!(
        part["data"]["landings"][0]["peak_disk_bytes"],
        json!(40 * GB)
    );
    assert_eq!(
        part["data"]["landings"][0]["container_only"],
        json!([{ "check": "ui:new", "commit": "2222222" }])
    );

    reopen(&mut conn, "T6", "2026-11-17T19:32:00Z");
    claim(&mut conn, "T6", FLEET, "2026-11-17T19:33:00Z");
    records::insert(
        &mut conn,
        &[record("cygnus", "T6", "disk-sample", "land", 94.0)],
    )
    .unwrap();
    assert_eq!(cloud(&conn, 24.0), part);
    release(&mut conn, "T6", FLEET, "2026-11-17T19:35:00Z");
    assert_eq!(cloud(&conn, 24.0), part);
}

#[test]
fn a_reopened_ticket_reclaimed_by_the_same_session_excludes_old_attempts() {
    let mut conn = hub::open_in_memory().unwrap();
    let base = Timestamp::parse("2026-11-17T18:00:00Z").unwrap();

    // T7: reopened ticket re-claimed by the same session/machine (`cse_repeat`); old attempt at
    // 18:05..18:45 must be excluded, keeping only the 19:35..19:50 claim.
    ticket(&conn, "T7", None);
    claim(&mut conn, "T7", RECLAIMED_CLOUD, "2026-11-17T18:00:00Z");
    land(&mut conn, "T7", RECLAIMED_CLOUD, "2026-11-17T18:46:00Z");
    reopen(&mut conn, "T7", "2026-11-17T19:32:00Z");
    claim(&mut conn, "T7", RECLAIMED_CLOUD, "2026-11-17T19:35:00Z");
    land(&mut conn, "T7", RECLAIMED_CLOUD, "2026-11-17T19:50:00Z");
    let t7_records = vec![
        as_cloud("cse_repeat", command("T7", "build", 5.0, 40.0, 0.0)),
        Record {
            peak_mb: 16 * 1024,
            ..as_cloud("cse_repeat", verb_end("T7", "land", 45.0, 45.0, old_disk()))
        },
        as_cloud("cse_repeat", command("T7", "build", 100.0, 5.0, 0.0)),
        as_cloud("cse_repeat", command("T7", "land", 102.0, 5.0, 0.0)),
        Record {
            peak_mb: 3 * 1024,
            ..as_cloud(
                "cse_repeat",
                verb_end(
                    "T7",
                    "land",
                    109.0,
                    10.0,
                    DiskObservation::Progress {
                        min_free_bytes: Some(70 * GB),
                        total_bytes: Some(100 * GB),
                        packs: Some(Vec::new()),
                    },
                ),
            )
        },
    ];
    records::insert(&mut conn, &t7_records).unwrap();
    container_failures::record(
        &conn,
        "T7",
        "cse_repeat",
        &container_failures::ContainerFailure {
            check: "ui:stale".to_owned(),
            commit: "3333333".to_owned(),
        },
        base.plus_seconds(30.0 * 60.0),
    )
    .unwrap();

    let part = cloud(&conn, 24.0);
    assert_eq!(
        part["lines"],
        json!([
            "T7       claude landed Tue Nov 17 11:50 AM  gate 10.0 min  building 5.0 min, testing \
             5.0 min, queued for cores 0.0 min  peak disk 30.0 GB, memory 3.0 GB  fresh pack \
             none  failed only in the container: none",
            "1 cloud landings, median gate 10.0 min over the 1 with gate time recorded",
        ])
    );
    assert_eq!(part["data"]["median_gate_s"], json!(600.0));
    assert_eq!(
        part["data"]["landings"][0]["peak_disk_bytes"],
        json!(30 * GB)
    );
    assert_eq!(part["data"]["landings"][0]["container_only"], json!([]));

    reopen(&mut conn, "T7", "2026-11-17T19:51:00Z");
    claim(&mut conn, "T7", RECLAIMED_CLOUD, "2026-11-17T19:52:00Z");
    records::insert(
        &mut conn,
        &[as_cloud(
            "cse_repeat",
            verb_end("T7", "land", 114.0, 2.0, old_disk()),
        )],
    )
    .unwrap();
    assert_eq!(cloud(&conn, 24.0), part);
    release(&mut conn, "T7", RECLAIMED_CLOUD, "2026-11-17T19:56:00Z");
    assert_eq!(cloud(&conn, 24.0), part);
}

fn complete_gate(conn: &mut Connection, (machine, session): (&str, &str), sample: &Value) -> u16 {
    let worker = dispatch::CloudWorker {
        ticket: "T8".parse().unwrap(),
        machine: machine.parse().unwrap(),
        session: session.parse().unwrap(),
    };
    let landed = serde_json::from_value(json!({
        "ticket": "T8", "machine": machine, "session": session,
        "work": {"commits": ["3a9e4c1"], "files": ["src/a.rs"], "note": "done"},
        "cloud_gate": sample,
    }))
    .unwrap();
    dispatch::land_for_cloud(
        conn,
        &worker,
        landed,
        "2026-11-17T18:40:00Z".parse().unwrap(),
        &[],
    )
    .status
}

/// Two requests can both pass authorization before either closes the ticket. Only the
/// first completion can supply a sample, even if the second one has different readings.
#[test]
fn the_first_completion_records_the_gate_of_the_landing_session_once() {
    let mut conn = hub::open_in_memory().unwrap();
    ticket(&conn, "T8", None);
    claim(&mut conn, "T8", CLOUD, "2026-11-17T18:00:00Z");
    records::insert(
        &mut conn,
        &[
            command("T8", "build", 5.0, 20.0, 1.0),
            verb_end("T8", "check", 10.0, 10.0, old_disk()),
            verb_end("T8", "land", 20.0, 10.0, old_disk()),
            command("T8", "build", 32.0, 5.0, 0.5),
            command("T8", "land", 38.0, 4.0, 0.25),
        ],
    )
    .unwrap();
    let pack = json!({
        "commit": "8c1f2ab9", "behind": 3, "bytes": 4 * GB, "refresh": false, "omitted": [],
    });
    let sample = json!({
        "started": "2026-11-17T18:30:00Z", "at": "2026-11-17T18:40:00Z",
        "peak_memory_bytes": 9 * GB, "total_bytes": 100 * GB, "min_free_bytes": 20 * GB,
        "packs": [pack],
    });
    assert_eq!(complete_gate(&mut conn, CLOUD, &sample), 200);
    let retry = json!({"started": "2026-11-17T18:20:00Z", "at": "2026-11-17T18:40:00Z"});
    assert_eq!(complete_gate(&mut conn, CLOUD, &retry), 200);
    assert_eq!(complete_gate(&mut conn, LANDING_CLOUD, &retry), 409);
    assert_eq!(records::of_ticket(&conn, "T8").unwrap().len(), 6);
    let part = cloud(&conn, 24.0);
    assert_eq!(
        part["data"]["landings"],
        json!([{
            "ticket": "T8", "provider": "claude", "landed_at": "2026-11-17T18:40:00.000Z", "gate_s": 600.0,
            "building_s": 300.0, "testing_s": 240.0, "queued_s": 45.0,
            "peak_disk_bytes": 80 * GB, "peak_memory_bytes": 9 * GB, "packs": [pack],
            "container_only": [],
        }])
    );

    reopen(&mut conn, "T8", "2026-11-17T19:00:00Z");
    claim(&mut conn, "T8", LANDING_CLOUD, "2026-11-17T19:01:00Z");
    records::insert(
        &mut conn,
        &[as_cloud(
            LANDING_CLOUD.1,
            verb_end("T8", "land", 41.0, 40.0, old_disk()),
        )],
    )
    .unwrap();
    assert_eq!(cloud(&conn, 24.0), part);
}

#[test]
fn a_gate_without_container_readings_keeps_its_duration_and_unknown_peaks() {
    let mut conn = hub::open_in_memory().unwrap();
    ticket(&conn, "T8", None);
    claim(&mut conn, "T8", CLOUD, "2026-11-17T18:00:00Z");
    let sample = json!({"started": "2026-11-17T18:30:00Z", "at": "2026-11-17T18:40:00Z"});
    assert_eq!(complete_gate(&mut conn, CLOUD, &sample), 200);
    let part = cloud(&conn, 24.0);
    let row = &part["data"]["landings"][0];
    assert_eq!(row["gate_s"], 600.0);
    for key in ["peak_disk_bytes", "peak_memory_bytes", "packs"] {
        assert_eq!(row.get(key), Some(&Value::Null));
    }
}

/// A native Codex Cloud thread, whose session ID is a UUID.
const CODEX: (&str, &str) = (
    "cloud-0199a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5b",
    "0199a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5b",
);
const CLAUDE: (&str, &str) = (
    "cloud-cse_0123456789abcdefghijKLMN",
    "cse_0123456789abcdefghijKLMN",
);

#[test]
fn each_landing_names_the_provider_that_landed_it_after_reassignment() {
    let mut conn = hub::open_in_memory().unwrap();
    for (id, earlier, landing, landed_at) in [
        ("T9", CODEX, CLAUDE, "2026-11-17T19:30:00Z"),
        ("T10", CLAUDE, CODEX, "2026-11-17T19:40:00Z"),
    ] {
        ticket(&conn, id, None);
        claim(&mut conn, id, earlier, "2026-11-17T18:00:00Z");
        release(&mut conn, id, earlier, "2026-11-17T18:10:00Z");
        claim(&mut conn, id, landing, "2026-11-17T18:20:00Z");
        land(&mut conn, id, landing, landed_at);
        let gate = as_cloud(landing.1, verb_end(id, "land", 60.0, 10.0, old_disk()));
        records::insert(&mut conn, &[gate]).unwrap();
    }

    let part = cloud(&conn, 24.0);
    assert_eq!(part["data"]["landings"][0]["provider"], "claude");
    assert_eq!(part["data"]["landings"][1]["provider"], "codex");
    let lines = part["lines"].as_array().unwrap();
    assert!(
        lines[0]
            .as_str()
            .unwrap()
            .starts_with("T9       claude landed ")
    );
    assert!(
        lines[1]
            .as_str()
            .unwrap()
            .starts_with("T10      codex  landed ")
    );
}
