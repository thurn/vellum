//! Which ticket's landing recorded each staging commit.

use ignite_core::ids::Commit;
use ignite_core::protocol::hub::LandedCommit;
use rusqlite::{Connection, params};

use crate::hub::results::parse;
use crate::{Result, StoreError};

/// The ticket whose landing recorded each of `commits`, in the order asked, leaving out commits
/// no landing recorded. A commit recorded by two landings belongs to the later one.
pub fn landed_commits(conn: &Connection, commits: &[Commit]) -> Result<Vec<LandedCommit>> {
    Ok(landings(conn, commits)?
        .into_iter()
        .map(|(landed, _)| landed)
        .collect())
}

/// Like [`landed_commits`], with the time of the landing that recorded each commit.
///
/// A ticket that is reopened and lands again replaces `tickets.landed`, so its earlier
/// landings' commits stay on staging with no current record. Those are read from the
/// ticket's history, which keeps every landing. Only commits that no current record names
/// pay for that scan.
pub(crate) fn landings(
    conn: &Connection,
    commits: &[Commit],
) -> Result<Vec<(LandedCommit, String)>> {
    type Row = (String, String, Option<String>, String);
    fn read(conn: &Connection, sql: &str, wanted: &[&str]) -> Result<Vec<Row>> {
        let wanted =
            serde_json::to_string(wanted).map_err(|e| StoreError::Invalid(e.to_string()))?;
        let mut statement = conn.prepare(sql)?;
        let rows = statement
            .query_map(params![wanted], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }
    let mut owner: std::collections::HashMap<String, (String, Option<String>, String)> =
        std::collections::HashMap::new();
    let wanted: Vec<&str> = commits.iter().map(Commit::as_str).collect();
    for (commit, ticket, gated_base, at) in read(
        conn,
        "SELECT landed_commit.value, tickets.id, json_extract(tickets.landed, '$.gated_base'),
                tickets.landed_at
         FROM tickets, json_each(tickets.landed, '$.commits') AS landed_commit
         WHERE tickets.landed IS NOT NULL
           AND landed_commit.value IN (SELECT value FROM json_each(?1))
         ORDER BY tickets.landed_at, tickets.id",
        &wanted,
    )? {
        owner.insert(commit, (ticket, gated_base, at));
    }
    let missing: Vec<&str> = wanted
        .iter()
        .copied()
        .filter(|commit| !owner.contains_key(*commit))
        .collect();
    if !missing.is_empty() {
        for (commit, ticket, gated_base, at) in read(
            conn,
            "SELECT landed_commit.value, h.ticket,
                    json_extract(h.change, '$.landed[1].gated_base'),
                    COALESCE(json_extract(h.change, '$.landed_at[1]'), h.at) AS landed_at
             FROM history h, json_each(h.change, '$.landed[1].commits') AS landed_commit
             WHERE json_type(h.change, '$.landed[1]') = 'object'
               AND landed_commit.value IN (SELECT value FROM json_each(?1))
             ORDER BY landed_at, h.ticket",
            &missing,
        )? {
            owner.insert(commit, (ticket, gated_base, at));
        }
    }
    commits
        .iter()
        .filter_map(|commit| {
            owner.get(commit.as_str()).map(|(ticket, gated_base, at)| {
                Ok((
                    LandedCommit {
                        commit: commit.clone(),
                        ticket: parse("ticket", ticket)?,
                        gated_base: gated_base
                            .as_deref()
                            .map(|base| parse("gated_base", base))
                            .transpose()?,
                        landed_at: Some(parse("landed_at", at)?),
                    },
                    at.clone(),
                ))
            })
        })
        .collect()
}
