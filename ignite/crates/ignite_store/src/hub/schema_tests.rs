use super::*;
use crate::migrate;

#[test]
fn a_new_database_is_at_the_last_version() {
    let conn = open_in_memory().unwrap();
    assert_eq!(migrate::version(&conn).unwrap(), MIGRATIONS.len() as u32);
}

#[test]
fn every_migration_is_additive_unless_it_says_otherwise() {
    migrate::assert_additive_unless_breaking(MIGRATIONS);
    // Only the rewrite of ticket IDs into capitals and the rebuild of the fix outcomes table
    // (a CHECK constraint cannot be widened in place) are breaking, so a rollback to a
    // release after them still opens.
    let breaking: Vec<u32> = MIGRATIONS
        .iter()
        .filter(|m| m.breaking())
        .map(|m| m.version)
        .collect();
    assert_eq!(breaking, [12, 73]);
}

/// Both the deployed schema and the schema before nightly rotation must
/// upgrade to the version with the bundle and stack tables.
#[test]
fn the_deployed_and_original_schemas_upgrade_to_the_bundle_tables() {
    assert_eq!(MIGRATIONS[101].sql, include_str!("slices.sql"));
    for from in [101, 98] {
        let mut conn = rusqlite::Connection::open_in_memory().unwrap();
        migrate::apply(&mut conn, &MIGRATIONS[..from]).unwrap();
        assert_eq!(migrate::version(&conn).unwrap() as usize, from);
        let upgraded = migrate::apply(&mut conn, MIGRATIONS).unwrap();
        assert_eq!(upgraded as usize, MIGRATIONS.len(), "from {from}");
        for table in [
            "dispatch_slices",
            "dispatch_stacks",
            "dispatch_stack_parts",
            "dispatch_stack_costs",
        ] {
            let count: i64 = conn
                .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
                .unwrap();
            assert_eq!(count, 0, "{table} from {from}");
        }
    }
}

/// The retired owner column stays in the schema.
#[test]
fn the_ticket_column_list_matches_the_live_columns() {
    let conn = open_in_memory().unwrap();
    let actual: Vec<String> = conn
        .prepare("SELECT name FROM pragma_table_info('tickets') WHERE name != 'owner'")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(|name| name.unwrap())
        .collect();
    let listed: Vec<&str> = tickets::TICKET_COLUMNS.split(',').map(str::trim).collect();
    assert_eq!(actual, listed);
}

#[test]
fn the_row_structs_match_the_schema() {
    let conn = open_in_memory().unwrap();
    crate::test_support::assert_rows_match_schema(&conn, rows::TABLES);
}

#[test]
fn a_read_only_open_neither_migrates_nor_writes() {
    let dir =
        ignite_core::test_files::temp_dir().join(format!("ignite-hub-ro-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("hub.sqlite");
    let _ = std::fs::remove_file(&path);
    // A database one migration behind this build, as the live hub's is when a newer
    // binary reads it.
    let behind = MIGRATIONS.len() - 1;
    let mut old = rusqlite::Connection::open(&path).unwrap();
    migrate::apply(&mut old, &MIGRATIONS[..behind]).unwrap();
    drop(old);
    let conn = open_read_only(&path).unwrap();
    let version: String = conn
        .query_row(
            "SELECT value FROM meta WHERE key = 'schema_version'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(version, behind.to_string());
    assert!(
        conn.execute("INSERT INTO aliases VALUES ('a', 'b.1')", [])
            .is_err()
    );
    drop(conn);
    assert!(open_read_only(&dir.join("missing.sqlite")).is_err());
    assert!(!dir.join("missing.sqlite").exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn reopening_a_file_keeps_its_rows() {
    let dir =
        ignite_core::test_files::temp_dir().join(format!("ignite-hub-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("hub.sqlite");
    let _ = std::fs::remove_file(&path);
    open(&path)
        .unwrap()
        .execute("INSERT INTO aliases VALUES ('old', 'a.1')", [])
        .unwrap();
    let conn = open(&path).unwrap();
    let id: String = conn
        .query_row("SELECT id FROM aliases WHERE alias = 'old'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(id, "a.1");
    drop(conn);
    std::fs::remove_dir_all(&dir).unwrap();
}
