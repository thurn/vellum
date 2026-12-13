use ignite_core::protocol::hub::{FixOutcome, FixSource, Record};
use ignite_store::hub::{MIGRATIONS, efficiency, fix_outcomes, records, tickets};
use ignite_store::migrate;
use rusqlite::Connection;
use serde_json::json;

use super::common::NOW;

fn indexes(conn: &Connection) -> Vec<String> {
    conn.prepare(
        "SELECT sql FROM sqlite_schema WHERE type = 'index'
         AND tbl_name = 'check_fix_outcomes' AND sql IS NOT NULL ORDER BY name",
    )
    .unwrap()
    .query_map([], |row| row.get(0))
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

#[test]
fn the_gate_migration_keeps_previous_rows_indexes_and_writers() {
    let old = &MIGRATIONS[..87];
    let mut conn = migrate::open_in_memory(old).unwrap();
    conn.execute(
        "INSERT INTO tickets (id, title, created_at, created_by, updated_at, version)
         VALUES ('T1', 'A task', ?1, 'worker', ?1, 1)",
        [NOW],
    )
    .unwrap();
    let insert_record = "INSERT INTO records
        (machine, ticket, verb, class, queued_s, wall_s, cpu_s, peak_mb, ignite, at)
        VALUES ('m-1', 'T1', 'build', 'agent', 0, 8, 15, 50, 'abc1234', ?1)";
    conn.execute(insert_record, [NOW]).unwrap();
    conn.execute(
        "INSERT INTO check_fix_outcomes
            (close_seq, check_name, ticket, at, outcome, source, first_bad, fixing_commit,
             failure_output, remedy_ticket)
         VALUES (1, 'unit:a', 'T1', ?1, 'test-only', 'regression', 'badd', '600d', 'failure', ''),
                (1, 'unit:a', 'T1', ?1, 'harness', 'flaky', NULL, '600d', NULL, NULL)",
        [NOW],
    )
    .unwrap();
    let now = NOW.parse().unwrap();
    let before = fix_outcomes::between(&conn, now, now, None).unwrap();
    let previous_indexes = indexes(&conn);
    migrate::apply(&mut conn, &MIGRATIONS[..88]).unwrap();
    assert_eq!(migrate::apply(&mut conn, old).unwrap(), 88);
    assert_eq!(indexes(&conn), previous_indexes);
    assert_eq!(
        fix_outcomes::between(&conn, now, now, None).unwrap(),
        before
    );
    let remedy: (String, String) = conn.query_row(
        "SELECT failure_output, remedy_ticket FROM check_fix_outcomes WHERE source = 'regression'",
        [], |row| Ok((row.get(0)?, row.get(1)?)),
    ).unwrap();
    assert_eq!(remedy, ("failure".into(), String::new()));
    conn.execute(insert_record, [NOW]).unwrap();
    let records = records::of_ticket(&conn, "T1").unwrap();
    assert_eq!(records.len(), 2);
    assert!(
        records
            .iter()
            .all(|r| r.operation_id.is_none() && r.build_reason.is_none())
    );
    let ticket = tickets::load(&conn, "T1").unwrap().unwrap();
    assert_eq!(ticket.title, "A task");
    assert_eq!((ticket.acceptance_id, ticket.frozen_weight), (None, None));

    for (seq, outcome) in [
        FixOutcome::Product,
        FixOutcome::TestOnly,
        FixOutcome::Harness,
        FixOutcome::None,
    ]
    .into_iter()
    .enumerate()
    {
        conn.execute(
            "INSERT INTO check_fix_outcomes (close_seq, check_name, ticket, at, outcome, source)
             VALUES (?1, 'unit:a', 'T1', ?2, ?3, 'gate')",
            rusqlite::params![seq as i64, NOW, outcome.as_str()],
        )
        .unwrap();
    }
    let gates: Vec<_> = fix_outcomes::between(&conn, now, now, None)
        .unwrap()
        .into_iter()
        .filter(|fix| fix.source == FixSource::Gate)
        .map(|fix| fix.outcome)
        .collect();
    assert_eq!(
        gates,
        [
            FixOutcome::None,
            FixOutcome::Harness,
            FixOutcome::TestOnly,
            FixOutcome::Product
        ]
    );
}

#[test]
fn retries_deduplicate_only_within_the_same_operation_and_build_reason() {
    #[derive(serde::Deserialize)]
    struct EarlierRecord {
        machine: String,
        verb: String,
    }
    let mut conn = ignite_store::hub::open_in_memory().unwrap();
    let wire = json!({
        "machine": "m-1", "ticket": "T1", "verb": "build", "class": "agent",
        "queued_s": 0.0, "wall_s": 1.0, "cpu_s": 2.0, "peak_mb": 50,
        "ignite": "abc1234", "at": NOW
    });
    let old: Record = serde_json::from_value(wire).unwrap();
    assert_eq!(old.operation_id, None);
    assert_eq!(old.build_reason, None);
    assert!(json!(old).get("operation_id").is_none());
    assert!(json!(old).get("build_reason").is_none());
    let mut build = old.clone();
    build.operation_id = Some("first".into());
    build.build_reason = Some("edited-package".into());
    // A reader from before attribution ignores the new keys. A newer writer can
    // also include fields the current hub has yet to learn.
    let mut attributed = json!(build);
    let earlier: EarlierRecord = serde_json::from_value(attributed.clone()).unwrap();
    assert_eq!(earlier.machine, "m-1");
    assert_eq!(earlier.verb, "build");
    attributed["extra_measurement"] = json!(12);
    assert_eq!(serde_json::from_value::<Record>(attributed).unwrap(), build);
    let mut other = build.clone();
    other.operation_id = Some("second".into());
    let mut retry = build.clone();
    retry.build_reason = Some("recheck".into());
    let batch = [old, build, other, retry];
    let ids = records::insert(&mut conn, &batch).unwrap();
    assert_eq!(records::insert(&mut conn, &batch).unwrap(), ids);
    assert_eq!(records::of_ticket(&conn, "T1").unwrap(), batch);
    let export = efficiency::records(&conn, 0, 10).unwrap();
    assert_eq!(json!(export[3])["operation_id"], "first");
    assert_eq!(json!(export[3])["build_reason"], "recheck");
}
