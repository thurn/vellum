//! The `staging_comparisons` table: what checks did on `staging` commits when landings ran them
//! there to tell their own failures from older ones (see "Landing" in `docs/ignite.md`).
//!
//! Each landing used to build `staging` for itself. In the 24 hours to 7:40 PM Pacific on
//! 2026-12-23 that took about 580 minutes, and five landings built the same product at the same
//! commit for the same answer. One landing now makes a comparison, and the others wait for it.
//!
//! A cloud container's results are not trusted by the fleet, and a check can fail only in a
//! container, so each kind of machine sees only its own kind's rows.

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{
    ComparedCheck, ComparisonReply, ComparisonRequest, ComparisonRun, ComparisonStep, KnownCheck,
    KnownRegression, ResultKey,
};
use ignite_core::time::Timestamp;

use crate::hub::results::parse;
use crate::hub::tips;
use crate::{Result, StoreError};

/// How long a comparison may run before another landing may begin it again. The builds of the
/// slowest ones took about 11 minutes. This only ends a wait on a landing whose machine is gone:
/// any other ends its comparison itself.
const RUNNING_S: f64 = 30.0 * 60.0;

/// How long a row is kept.
const KEPT_S: f64 = 24.0 * 3_600.0;

/// How many comparisons of one check a reply holds.
const RUNS: i64 = 5;

/// The longest verdict stored. A check reads up to a few thousand paths.
const MAX_VERDICT_BYTES: usize = 1024 * 1024;

/// The kind of machine a landing runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Cloud,
    Fleet,
}

impl Place {
    fn as_str(self) -> &'static str {
        match self {
            Place::Cloud => "cloud",
            Place::Fleet => "fleet",
        }
    }
}

/// The commits where a landing on a fleet machine compared the check of `key` and saw it fail with
/// exactly that key.
pub fn fleet_failures(conn: &Connection, key: &ResultKey) -> Result<Vec<Commit>> {
    let rows: Vec<(String, String)> = conn
        .prepare(
            "SELECT commit_sha, verdict FROM staging_comparisons
             WHERE check_name = ?1 AND place = ?2 AND verdict IS NOT NULL",
        )?
        .query_map(
            params![key.check.as_str(), Place::Fleet.as_str()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?
        .collect::<rusqlite::Result<_>>()?;
    let mut commits = Vec::new();
    for (commit, verdict) in rows {
        let verdict: ComparedCheck =
            serde_json::from_str(&verdict).map_err(|error| StoreError::Invalid(error.to_string()))?;
        if verdict.outcome == Outcome::Fail && verdict.failed_key.as_ref() == Some(key) {
            commits.push(parse("commit", &commit)?);
        }
    }
    Ok(commits)
}

/// Answers `request`, from a landing at `place`.
pub fn answer(
    conn: &mut Connection,
    place: Place,
    request: &ComparisonRequest,
    now: Timestamp,
) -> Result<ComparisonReply> {
    let ComparisonRequest { ticket, os, step } = request;
    let known = match step {
        ComparisonStep::Look { checks } => checks
            .iter()
            .map(|check| look(conn, place, *os, check, now))
            .collect::<Result<_>>()?,
        ComparisonStep::Begin { commit, checks } => {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            tx.execute(
                "DELETE FROM staging_comparisons WHERE began_at < ?1",
                [now.plus_seconds(-KEPT_S).to_string()],
            )?;
            let mut granted = Vec::new();
            for check in checks {
                // The landing's own row is one that an earlier `ignite land` never ended.
                let begun = tx.execute(
                    "INSERT INTO staging_comparisons
                         (check_name, place, os, commit_sha, ticket, began_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                     ON CONFLICT DO UPDATE SET ticket = ?5, began_at = ?6
                     WHERE verdict IS NULL AND (ticket = ?5 OR began_at < ?7)",
                    params![
                        check.as_str(),
                        place.as_str(),
                        os.as_str(),
                        commit.as_str(),
                        ticket.as_str(),
                        now.to_string(),
                        now.plus_seconds(-RUNNING_S).to_string(),
                    ],
                )?;
                if begun > 0 {
                    granted.push(KnownCheck {
                        check: check.clone(),
                        regression: None,
                        runs: Vec::new(),
                    });
                }
            }
            tx.commit()?;
            granted
        }
        ComparisonStep::End {
            commit,
            checks,
            verdicts,
        } => {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            for check in checks {
                let verdict = verdicts.iter().find(|v| v.check == *check);
                end(&tx, place, *os, ticket, commit, check, verdict)?;
            }
            tx.commit()?;
            Vec::new()
        }
    };
    Ok(ComparisonReply { checks: known })
}

/// Stores the verdict of a comparison that `ticket` still holds, or deletes the row of one that
/// answered nothing.
fn end(
    conn: &Connection,
    place: Place,
    os: Os,
    ticket: &TicketId,
    commit: &Commit,
    check: &CheckName,
    verdict: Option<&ComparedCheck>,
) -> Result<()> {
    let text = verdict
        .filter(|v| matches!(v.outcome, Outcome::Pass | Outcome::Fail))
        .map(serde_json::to_string)
        .transpose()
        .map_err(|e| StoreError::Invalid(e.to_string()))?
        .filter(|text| text.len() <= MAX_VERDICT_BYTES);
    let row = "check_name = ?1 AND place = ?2 AND os = ?3 AND commit_sha = ?4 AND ticket = ?5
               AND verdict IS NULL";
    let key = [
        check.as_str(),
        place.as_str(),
        os.as_str(),
        commit.as_str(),
        ticket.as_str(),
    ];
    match text {
        Some(text) => conn.execute(
            &format!("UPDATE staging_comparisons SET verdict = ?6 WHERE {row}"),
            params![key[0], key[1], key[2], key[3], key[4], text],
        )?,
        None => conn.execute(&format!("DELETE FROM staging_comparisons WHERE {row}"), key)?,
    };
    Ok(())
}

fn look(
    conn: &Connection,
    place: Place,
    os: Os,
    check: &CheckName,
    now: Timestamp,
) -> Result<KnownCheck> {
    let runs = conn
        .prepare_cached(
            "SELECT commit_sha, ticket, verdict FROM staging_comparisons
             WHERE check_name = ?1 AND place = ?2 AND os = ?3
               AND began_at >= CASE WHEN verdict IS NULL THEN ?4 ELSE ?5 END
             ORDER BY began_at DESC LIMIT ?6",
        )?
        .query_map(
            params![
                check.as_str(),
                place.as_str(),
                os.as_str(),
                now.plus_seconds(-RUNNING_S).to_string(),
                now.plus_seconds(-KEPT_S).to_string(),
                RUNS,
            ],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                ))
            },
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?
        .into_iter()
        .map(|(commit, ticket, verdict)| {
            Ok(ComparisonRun {
                commit: parse("commit_sha", &commit)?,
                ticket: parse("ticket", &ticket)?,
                verdict: verdict
                    .map(|text| serde_json::from_str(&text))
                    .transpose()
                    .map_err(|e| StoreError::Invalid(e.to_string()))?,
            })
        })
        .collect::<Result<_>>()?;
    Ok(KnownCheck {
        check: check.clone(),
        regression: regression(conn, check)?,
        runs,
    })
}

/// The check's open regression, with every commit its ticket has landed. A ticket that landed
/// more than once keeps only its last landing, so the others come from its history.
fn regression(conn: &Connection, check: &CheckName) -> Result<Option<KnownRegression>> {
    let row = conn
        .prepare_cached(
            "SELECT r.ticket, r.first_bad FROM regressions r JOIN tickets t ON t.id = r.ticket
             WHERE r.check_name = ?1 AND t.status != 'closed' AND r.state IN (?2, ?3)",
        )?
        .query_row(params![check.as_str(), tips::OPEN, tips::REOPENED], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .optional()?;
    // A regression whose commit is not known says nothing about `staging`.
    let Some((ticket, Ok(fails_at))) = row.map(|(id, bad)| (id, bad.parse::<Commit>())) else {
        return Ok(None);
    };
    let repairs = conn
        .prepare_cached(
            "SELECT c.value FROM tickets t, json_each(t.landed, '$.commits') c
             WHERE t.id = ?1 AND t.landed IS NOT NULL
             UNION
             SELECT c.value FROM history h, json_each(h.change, '$.landed[1].commits') c
             WHERE h.ticket = ?1 AND json_type(h.change, '$.landed[1]') = 'object'",
        )?
        .query_map([&ticket], |row| row.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(Some(KnownRegression {
        ticket: parse("ticket", &ticket)?,
        fails_at,
        repairs: repairs
            .iter()
            .map(|commit| parse("commit", commit))
            .collect::<Result<_>>()?,
    }))
}

#[cfg(test)]
#[path = "staging_comparisons_tests.rs"]
mod tests;
