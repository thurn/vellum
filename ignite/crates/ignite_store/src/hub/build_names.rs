//! Data migration for the names of a broken build in the stored incidents and in the candidate
//! round's state. The incidents once named the flag of a build check that failed at the `staging`
//! tip after a ref that tip rounds moved, and the candidate round named its early cut after it.

use rusqlite::{OptionalExtension, Transaction, params};
use serde_json::Value;

use crate::{Result, StoreError};

/// The old and new names of the incident fields. The old name stays beside the new one, so a
/// hub rolled back to an older build still reads its incidents.
const FIELDS: [(&str, &str); 2] = [
    ("broken_green", "broken_build"),
    ("green_broken_at", "build_broken_at"),
];

/// The old and new names of the early cut in the candidate round's state.
const CUT: (&str, &str) = ("green_restored", "build_restored");

/// Copies each old incident field to its new name, and renames the early cut in the candidate
/// round's state.
pub fn rename(transaction: &Transaction<'_>) -> Result<()> {
    let rows: Vec<(String, String, String)> = {
        let mut statement = transaction.prepare(
            "SELECT oldest_outstanding_landing, failure_signature, details FROM incidents",
        )?;
        statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
            .collect::<rusqlite::Result<_>>()?
    };
    for (oldest, signature, details) in rows {
        let mut value: Value = serde_json::from_str(&details)
            .map_err(|e| StoreError::Invalid(format!("incident at {oldest}: {e}")))?;
        if copy_fields(&mut value) {
            transaction.execute(
                "UPDATE incidents SET details = ?3
                 WHERE oldest_outstanding_landing = ?1 AND failure_signature = ?2",
                params![oldest, signature, value.to_string()],
            )?;
        }
    }
    let state: Option<String> = transaction
        .query_row(
            "SELECT value FROM meta WHERE key = 'shared_candidate'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    if let Some(text) = state {
        let mut value: Value = serde_json::from_str(&text)
            .map_err(|e| StoreError::Invalid(format!("candidate state: {e}")))?;
        if rename_cut(&mut value) {
            transaction.execute(
                "UPDATE meta SET value = ?1 WHERE key = 'shared_candidate'",
                params![value.to_string()],
            )?;
        }
    }
    Ok(())
}

/// Adds the new name beside every old one in `value`, at any depth; whether anything changed.
fn copy_fields(value: &mut Value) -> bool {
    let mut changed = false;
    match value {
        Value::Object(map) => {
            for (old, new) in FIELDS {
                if let Some(held) = map.get(old).cloned()
                    && !map.contains_key(new)
                {
                    map.insert(new.to_owned(), held);
                    changed = true;
                }
            }
            for child in map.values_mut() {
                changed |= copy_fields(child);
            }
        }
        Value::Array(items) => {
            for item in items {
                changed |= copy_fields(item);
            }
        }
        _ => {}
    }
    changed
}

/// Renames every string that is the old early cut, at any depth; whether anything changed.
fn rename_cut(value: &mut Value) -> bool {
    match value {
        Value::String(text) if text == CUT.0 => {
            CUT.1.clone_into(text);
            true
        }
        Value::Object(map) => map
            .values_mut()
            .fold(false, |changed, v| rename_cut(v) | changed),
        Value::Array(items) => items
            .iter_mut()
            .fold(false, |changed, v| rename_cut(v) | changed),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn stored_incidents_and_the_early_cut_get_their_new_names() {
        let mut conn = crate::hub::open_in_memory().unwrap();
        let details = json!({
            "view": {"green_broken_at": "2026-12-18T20:00:00Z", "obstacles": [
                {"check": "unit:a", "broken_green": true},
                {"check": "unit:b", "broken_green": false},
            ]},
            "pending": [{"check": "unit:a", "broken_green": true}],
        });
        conn.execute(
            "INSERT INTO incidents (oldest_outstanding_landing, failure_signature, state,
                 last_evidence_at, empty_rounds, details)
             VALUES ('aaaa', 'sig', 'active', 'now', 0, ?1)",
            [details.to_string()],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO meta (key, value) VALUES ('shared_candidate', ?1)",
            [json!({"status": {"urgent": "green_restored"}}).to_string()],
        )
        .unwrap();

        let transaction = conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .unwrap();
        rename(&transaction).unwrap();
        transaction.commit().unwrap();

        let read = |sql: &str| -> Value {
            let text: String = conn.query_row(sql, [], |row| row.get(0)).unwrap();
            serde_json::from_str(&text).unwrap()
        };
        let details = read("SELECT details FROM incidents");
        assert_eq!(details["view"]["build_broken_at"], "2026-12-18T20:00:00Z");
        assert_eq!(details["view"]["green_broken_at"], "2026-12-18T20:00:00Z");
        assert_eq!(details["view"]["obstacles"][0]["broken_build"], true);
        assert_eq!(details["view"]["obstacles"][1]["broken_build"], false);
        assert_eq!(details["pending"][0]["broken_build"], true);
        let state = read("SELECT value FROM meta WHERE key = 'shared_candidate'");
        assert_eq!(state["status"]["urgent"], "build_restored");
    }
}
