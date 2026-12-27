//! Updating ticket columns and the matching feed history in one transaction.
use ignite_core::time::Timestamp;
use ignite_store::{StoreError, hub::feed};
use rusqlite::{Connection, params};
use serde_json::{Map, Value, json};

/// Writes ticket columns that the batch's fields do not cover (the session, tree and what
/// landed), as one change: the next feed position becomes the ticket's version, with a history
/// row of `{column: [old, new]}`, so that a reader caching on the feed position sees it.
pub(crate) fn set_columns(
    conn: &Connection,
    id: &str,
    actor: &str,
    columns: &[(&str, Value)],
    now: Timestamp,
) -> Result<(), StoreError> {
    let mut change = Map::new();
    for (column, new) in columns {
        let old: Option<String> = conn.query_row(
            &format!("SELECT {column} FROM tickets WHERE id = ?1"),
            [id],
            |row| row.get(0),
        )?;
        let old = old.map_or(Value::Null, |text| {
            serde_json::from_str(&text).unwrap_or(Value::String(text))
        });
        if old != *new {
            change.insert((*column).to_owned(), json!([old, new]));
        }
    }
    if change.is_empty() {
        return Ok(());
    }
    let seq = feed::next_seq(conn)?;
    for (column, new) in columns {
        let text = match new {
            Value::Null => None,
            Value::String(text) => Some(text.clone()),
            other => Some(other.to_string()),
        };
        conn.execute(
            &format!("UPDATE tickets SET {column} = ?1 WHERE id = ?2"),
            params![text, id],
        )?;
    }
    conn.execute(
        "UPDATE tickets SET updated_at = ?1, version = ?2 WHERE id = ?3",
        params![now.to_string(), seq.0 as i64, id],
    )?;
    conn.execute(
        "INSERT INTO history (ticket, seq, actor, at, change) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            id,
            seq.0 as i64,
            actor,
            now.to_string(),
            Value::Object(change).to_string()
        ],
    )?;
    feed::record(
        conn,
        &ignite_core::protocol::tickets::FeedChange {
            seq,
            kind: "ticket".to_owned(),
            ticket: id.parse().ok(),
            name: None,
        },
    )
}

/// Adds `{field: [null, value]}` to the history of the ticket `id`, for an event that changes
/// none of its columns, such as the stages of a cloud launch.
pub(crate) fn note_history(
    conn: &Connection,
    id: &str,
    actor: &str,
    field: &str,
    value: &Value,
    now: Timestamp,
) -> Result<(), StoreError> {
    let seq = feed::next_seq(conn)?;
    conn.execute(
        "UPDATE tickets SET updated_at = ?1, version = ?2 WHERE id = ?3",
        params![now.to_string(), seq.0 as i64, id],
    )?;
    conn.execute(
        "INSERT INTO history (ticket, seq, actor, at, change) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            id,
            seq.0 as i64,
            actor,
            now.to_string(),
            json!({ field: [null, value] }).to_string()
        ],
    )?;
    Ok(())
}
