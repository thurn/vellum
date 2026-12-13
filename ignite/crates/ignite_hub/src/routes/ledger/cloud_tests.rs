//! The cloud part against a seeded hub: which landings it lists, how it bounds each gate, and
//! what it prints for a landing from before the container's peaks were sent.

use rusqlite::{Connection, params};
use serde_json::{Value, json};

use ignite_core::protocol::Class;
use ignite_core::protocol::hub::{DiskObservation, PackTaken, Record};
use ignite_core::time::Timestamp;
use ignite_store::hub::{self, container_failures, records};

use super::RECORDS_SQL;

const NOW: &str = "2026-11-17T20:00:00.000Z";
const GB: u64 = 1 << 30;

fn landed(conn: &Connection, id: &str, landed_at: &str) {
    conn.execute(
        "INSERT INTO tickets (id, title, type, status, created_at, updated_at, created_by,
                              version, landed_at)
         VALUES (?1, 'A title', 'task', 'closed', '2026-11-17T08:00:00Z',
                 '2026-11-17T08:00:00Z', 'seed', 1, ?2)",
        params![id, landed_at],
    )
    .unwrap();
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
        disk: None,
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
    assert_eq!(reply["parts"].as_array().unwrap().len(), 1);
    reply["parts"][0].clone()
}

#[test]
fn each_cloud_landing_shows_its_gate_split_peaks_and_container_failures() {
    let mut conn = hub::open_in_memory().unwrap();
    // A landing after this change: an earlier `ignite check` and its build stay out of the gate,
    // which ran from 18:50 to 19:40.
    landed(&conn, "T1", "2026-11-17T19:41:00Z");
    let pack = PackTaken {
        commit: "8c1f2ab9".to_owned(),
        behind: 3,
        bytes: 4 * GB,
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
    landed(&conn, "T2", "2026-11-17T19:00:00Z");
    let old = vec![
        verb_end("T2", "check", 0.0, 0.0, old_disk()),
        command("T2", "build", 20.0, 12.0, 0.0),
        verb_end("T2", "land", 40.0, 0.0, old_disk()),
    ];
    records::insert(&mut conn, &old).unwrap();

    // A fleet landing, and a cloud landing before the period, are left out.
    landed(&conn, "T3", "2026-11-17T19:00:00Z");
    landed(&conn, "T4", "2026-11-16T19:00:00Z");
    let others = vec![
        record("m-1", "T3", "build", "engine", 10.0),
        command("T4", "build", -1500.0, 5.0, 0.0),
    ];
    records::insert(&mut conn, &others).unwrap();

    let part = cloud(&conn, 24.0);
    assert_eq!(part["name"], "cloud");
    assert_eq!(
        part["lines"],
        json!([
            "T2       landed Tue Nov 17 11:00 AM  gate not recorded  building 12.0 min, testing \
             0.0 min, queued for cores 0.0 min  peak disk not recorded, memory not recorded  \
             fresh pack not recorded  failed only in the container: none",
            "T1       landed Tue Nov 17 11:41 AM  gate 50.0 min  building 20.0 min, testing \
             25.0 min, queued for cores 3.5 min  peak disk 80.0 GB, memory 9.0 GB  fresh pack \
             8c1f2ab (3 behind)  failed only in the container: ui:overlap",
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
        .query_map(["T1"], |row| row.get::<_, String>(3))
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
