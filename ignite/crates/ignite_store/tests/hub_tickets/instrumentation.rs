use ignite_core::protocol::hub::{FixOutcome, FixSource, Record};
use ignite_store::hub::{self, MIGRATIONS, efficiency, fix_outcomes, records, tickets};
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

// The original products and between readers failed the entire query on an
// unfamiliar source. The wire format cannot hide a row from these readers.
fn legacy_sources(conn: &Connection, filter: &str, args: impl rusqlite::Params) -> Vec<FixSource> {
    let mut statement = conn.prepare(&format!(
        "SELECT close_seq, check_name, ticket, at, outcome, source, first_bad, fixing_commit,
                failure_output, remedy_ticket
         FROM check_fix_outcomes WHERE {filter} ORDER BY at DESC, close_seq DESC, check_name, source"
    )).unwrap();
    statement
        .query_map(args, |row| {
            Ok(match row.get::<_, String>(5)?.as_str() {
                "regression" => FixSource::Regression,
                "flaky" => FixSource::Flaky,
                other => panic!("unknown fix source {other:?}"),
            })
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn legacy_history(conn: &Connection, expected: &[FixSource]) {
    assert_eq!(legacy_sources(conn, "outcome = 'product'", []), expected);
    assert_eq!(
        legacy_sources(
            conn,
            "at BETWEEN ?1 AND ?2 AND check_name = ?3",
            [NOW, NOW, "unit:a"]
        ),
        expected
    );
}

fn split_counts(conn: &Connection) -> (i64, i64) {
    conn.query_row(
        "SELECT (SELECT count(*) FROM check_fix_outcomes WHERE source='gate'),
                (SELECT count(*) FROM gate_fix_outcomes)",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .unwrap()
}

#[test]
fn gate_history_survives_old_readers_writers_and_repeated_upgrades() {
    let dir =
        ignite_core::test_files::temp_dir().join(format!("ignite-gate-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("hub.sqlite");
    let _ = std::fs::remove_file(&path);
    let conn = migrate::open(&path, &MIGRATIONS[..92]).unwrap();
    conn.execute(
        "INSERT INTO check_fix_outcomes
            (close_seq,check_name,ticket,at,outcome,source,first_bad,fixing_commit,failure_output,remedy_ticket)
         VALUES (1,'unit:a','T1',?1,'product','regression','badd','600d',NULL,NULL),
                (1,'unit:a','T1',?1,'product','flaky',NULL,'600d',NULL,NULL),
                (1,'unit:a','T1',?1,'product','gate','badd','600d','detail','T2')",
        [NOW],
    ).unwrap();
    let previous_indexes = indexes(&conn);
    drop(conn);
    let snapshot = hub::open_read_only(&path).unwrap();
    let now = NOW.parse().unwrap();
    let before = fix_outcomes::products(&snapshot).unwrap();
    assert_eq!(before.len(), 3);
    assert_eq!(
        fix_outcomes::between(&snapshot, now, now, None).unwrap(),
        before
    );
    assert_eq!(migrate::version(&snapshot).unwrap(), 92);
    drop(snapshot);

    let conn = hub::open(&path).unwrap();
    let version = migrate::version(&conn).unwrap();
    assert_eq!(split_counts(&conn), (0, 1));
    assert!(
        previous_indexes
            .iter()
            .all(|sql| indexes(&conn).contains(sql))
    );
    assert_eq!(fix_outcomes::products(&conn).unwrap(), before);
    let gate: (String, String) = conn
        .query_row(
            "SELECT failure_output, remedy_ticket FROM gate_fix_outcomes",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(gate, ("detail".into(), "T2".into()));
    drop(conn);

    verify_rollback(&path, version);
    std::fs::remove_dir_all(&dir).unwrap();
}

fn verify_rollback(path: &std::path::Path, version: u32) {
    let now = NOW.parse().unwrap();
    let conn = migrate::open(path, &MIGRATIONS[..87]).unwrap();
    assert_eq!(migrate::version(&conn).unwrap(), version);
    legacy_history(&conn, &[FixSource::Flaky, FixSource::Regression]);
    conn.execute(
        "INSERT INTO check_fix_outcomes (close_seq, check_name, ticket, at, outcome, source)
         VALUES (2,'unit:a','T1',?1,'product','regression')",
        [NOW],
    )
    .unwrap();
    drop(conn);

    // The intermediate writer can replay a close that the split already moved.
    // A read-only client sees its latest copy immediately, without draining it.
    let conn = migrate::open(path, &MIGRATIONS[..88]).unwrap();
    conn.execute(
        "INSERT INTO check_fix_outcomes
            (close_seq,check_name,ticket,at,outcome,source,fixing_commit,remedy_ticket)
         VALUES (1,'unit:a','T1',?1,'product','gate','cafe',''),
                (2,'unit:a','T1',?1,'product','gate','cafe','')",
        [NOW],
    )
    .unwrap();
    assert_eq!(fix_outcomes::pending_remedy_mark(&conn).unwrap(), "2|0");
    drop(conn);
    let snapshot = hub::open_read_only(path).unwrap();
    let replayed = fix_outcomes::products(&snapshot).unwrap();
    assert_eq!(replayed.len(), 5);
    let gates: Vec<_> = replayed
        .iter()
        .filter(|fix| fix.source == FixSource::Gate)
        .map(|fix| fix.fixing_commit.as_ref().unwrap().as_str())
        .collect();
    assert_eq!(gates, ["cafe", "cafe"]);
    assert_eq!(split_counts(&snapshot), (2, 1));
    drop(snapshot);

    for _ in 0..2 {
        let conn = hub::open(path).unwrap();
        legacy_history(
            &conn,
            &[
                FixSource::Regression,
                FixSource::Flaky,
                FixSource::Regression,
            ],
        );
        assert_eq!(split_counts(&conn), (0, 2));
        assert_eq!(fix_outcomes::products(&conn).unwrap(), replayed);
        assert_eq!(
            fix_outcomes::between(&conn, now, now, None).unwrap(),
            replayed
        );
    }
}
