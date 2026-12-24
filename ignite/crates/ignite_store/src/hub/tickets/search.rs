//! Finding tickets by words of their title, body or ID.

use std::cmp::Reverse;
use std::collections::HashSet;

use ignite_core::protocol::tickets::Status;
use rusqlite::{Connection, params_from_iter};

use super::{collect_strings, status_name};
use crate::hub::batch::roots::PREFIXES as ROOT_PREFIXES;
use crate::{Result, StoreError};

/// The IDs of the tickets that hold every word of `phrase` in their title, body or ID, in any
/// order and case, and of those whose ID or one of whose aliases starts with the whole phrase.
/// The tickets that match by title, ID prefix or alias come first; each part is in order of
/// priority and then newest first.
pub(super) fn ids(conn: &Connection, phrase: &str, status: Option<Status>) -> Result<Vec<String>> {
    let phrase = phrase.trim();
    if phrase.is_empty() {
        return Err(StoreError::Rejected("search query is required".to_owned()));
    }
    let lower = phrase.to_lowercase();
    let words: Vec<&str> = lower.split_whitespace().collect();
    let id_prefixes = id_prefixes(phrase);
    let aliased = aliased(conn, &lower)?;

    // The status narrows the rows before SQLite reads their text, and the rows are sorted here
    // so that SQLite does not carry every body through its sorter.
    let filter = status.map_or("", |_| " WHERE status = ?1");
    let mut statement = conn.prepare(&format!(
        "SELECT id, priority, created_at, title, body FROM tickets{filter}"
    ))?;
    let mut rows = statement.query(params_from_iter(status.map(status_name)))?;
    let mut found = Vec::new();
    while let Some(row) = rows.next()? {
        let id = row.get_ref(0)?.as_str().map_err(rusqlite::Error::from)?;
        let title = row.get_ref(3)?.as_str().map_err(rusqlite::Error::from)?;
        let title = title.to_lowercase();
        let first = words.iter().all(|word| title.contains(word))
            || id_prefixes.iter().any(|prefix| id.starts_with(prefix))
            || aliased.contains(id);
        if !first {
            let lower_id = id.to_lowercase();
            let mut rest = words
                .iter()
                .filter(|word| !title.contains(**word) && !lower_id.contains(**word))
                .peekable();
            if rest.peek().is_some() {
                let body = row.get_ref(4)?.as_str().map_err(rusqlite::Error::from)?;
                let body = body.to_lowercase();
                if !rest.all(|word| body.contains(word)) {
                    continue;
                }
            }
        }
        let priority: i64 = row.get(1)?;
        let created_at: String = row.get(2)?;
        found.push((!first, priority, Reverse(created_at), id.to_owned()));
    }
    found.sort_unstable();
    Ok(found.into_iter().map(|(.., id)| id).collect())
}

/// What an ID that `phrase` abbreviates can start with: the phrase in capitals, with and
/// without each root letter and an old project prefix.
fn id_prefixes(phrase: &str) -> Vec<String> {
    let upper = phrase.to_ascii_uppercase();
    let without_project = upper
        .split_once('-')
        .map_or(upper.as_str(), |(_, rest)| rest);
    let mut prefixes = vec![upper.clone()];
    for letter in ROOT_PREFIXES {
        prefixes.push(format!("{letter}{upper}"));
        if without_project != upper {
            prefixes.push(format!("{letter}{without_project}"));
        }
    }
    // Every ID starts with a letter, so a lone letter would match a whole kind.
    prefixes.retain(|prefix| prefix.len() > 1);
    prefixes
}

/// The tickets with an alias that starts with `phrase`, which is in lowercase as aliases are,
/// with or without an old project prefix.
fn aliased(conn: &Connection, phrase: &str) -> Result<HashSet<String>> {
    let without_project = phrase.split_once('-').map_or(phrase, |(_, rest)| rest);
    if without_project.is_empty() {
        return Ok(HashSet::new());
    }
    let found = collect_strings(
        conn,
        "SELECT id FROM aliases WHERE instr(alias, ?1) = 1 OR instr(alias, ?2) = 1",
        &[phrase, without_project],
    )?;
    Ok(found.into_iter().collect())
}
