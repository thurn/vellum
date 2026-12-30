//! The `staging_comparisons` table: what checks did on `staging` commits when landings ran them
//! there to tell their own failures from older ones (see "Landing" in `docs/ignite.md`).
//!
//! Each landing used to build `staging` for itself. In the 24 hours to 7:40 PM Pacific on
//! 2026-12-23 that took about 580 minutes, and five landings built the same product at the same
//! commit for the same answer. One landing now makes a comparison, and the others wait for it.
//!
//! A cloud container's results are not trusted by the fleet, and a check can fail only in a
//! container, so each kind of machine sees only its own kind's rows.
//!
//! The `staging_refusals` table holds the landings refused without a comparison, because their
//! failing check had passed on `staging` before. In the 6 hours to 1:13 PM Pacific on
//! 2026-12-24, 44 of 73 long builds of `staging` in landings only confirmed such a pass. A ticket
//! with a row there makes the comparison in its next landing, so a wrong refusal costs one retry.

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{
    ComparedCheck, ComparisonReply, ComparisonRequest, ComparisonRun, ComparisonStep, KnownCheck,
    KnownRegression, ResultKey, StagingPass, VerifiedRun,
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

/// How long after a failure on `staging` a pass there is no evidence against a change.
const DISPUTED_S: f64 = 2.0 * 3_600.0;

/// How many passes of one check a reply holds. The landing uses those in its base's history.
const PASSES: usize = 50;

/// How many commits where the fleet saw one check fail a reply holds, beside its verifications.
const FAILURES: i64 = 20;

/// How many fleet verifications of one check a reply holds.
const VERIFIED: i64 = 50;

/// How many comparisons of one check a reply holds.
const RUNS: i64 = 5;

/// The metadata key of a ticket that asks the fleet to verify failures on `staging`.
pub const VERIFICATION_KEY: &str = "baseline_verification";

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

/// Whether the fleet's result for exactly `key` is a failure on `staging`, seen in a tip round or
/// in a landing's comparison. A hub that knows of one files no repair for the same failure at an
/// older commit, whatever its age, so this has no time limit either.
fn fleet_failed(conn: &Connection, key: &ResultKey) -> Result<bool> {
    let tip_round = conn
        .prepare_cached(
            "SELECT EXISTS (
                 SELECT 1 FROM records b
                 WHERE b.id = r.record AND b.machine = r.machine AND b.verb = 'tip'
             ) FROM results r
             WHERE r.check_name = ?1 AND r.hash = ?2 AND r.platform = ?3
               AND r.outcome = 'fail' AND r.machine NOT GLOB 'cloud-*'",
        )?
        .query_row(
            params![
                key.check.as_str(),
                key.hash.as_str(),
                key.platform.map_or("", Os::as_str),
            ],
            |row| row.get::<_, bool>(0),
        )
        .optional()?;
    Ok(match tip_round {
        Some(seen) => seen || !fleet_failures(conn, key)?.is_empty(),
        None => false,
    })
}

/// The commits where a landing on a fleet machine compared the check of `key` and saw it fail with
/// exactly that key.
pub fn fleet_failures(conn: &Connection, key: &ResultKey) -> Result<Vec<Commit>> {
    let rows: Vec<(String, String)> = conn
        .prepare(
            "SELECT commit_sha, verdict FROM staging_comparisons
             WHERE check_name = ?1 AND place = ?2 AND verdict IS NOT NULL",
        )?
        .query_map(params![key.check.as_str(), Place::Fleet.as_str()], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect::<rusqlite::Result<_>>()?;
    let mut commits = Vec::new();
    for (commit, verdict) in rows {
        let verdict: ComparedCheck = serde_json::from_str(&verdict)
            .map_err(|error| StoreError::Invalid(error.to_string()))?;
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
            .map(|check| look(conn, place, *os, ticket, check, now))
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
                    granted.push(named(check));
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
        ComparisonStep::Refuse { checks } => {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            tx.execute(
                "DELETE FROM staging_refusals WHERE at < ?1",
                [now.plus_seconds(-KEPT_S).to_string()],
            )?;
            for check in checks {
                tx.execute(
                    "INSERT OR REPLACE INTO staging_refusals (check_name, ticket, at)
                     VALUES (?1, ?2, ?3)",
                    params![check.as_str(), ticket.as_str(), now.to_string()],
                )?;
            }
            tx.commit()?;
            checks.iter().map(named).collect()
        }
    };
    Ok(ComparisonReply { checks: known })
}

/// A reply's row that only names `check`.
fn named(check: &CheckName) -> KnownCheck {
    KnownCheck {
        check: check.clone(),
        regression: None,
        runs: Vec::new(),
        passes: Vec::new(),
        repairs: Vec::new(),
        verified: Vec::new(),
        disputed: false,
        refused: false,
    }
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
        .map(|v| {
            let text = serde_json::to_string(v)?;
            if text.len() <= MAX_VERDICT_BYTES || v.express.is_none() || v.outcome != Outcome::Fail
            {
                return Ok(text);
            }
            // A verbose test can crowd the entire comparison out of the hub.
            // Keep every input and the failure key. Only shorten the diagnostic.
            let mut compact = v.clone();
            let start = v
                .output
                .floor_char_boundary(v.output.len().saturating_sub(8192));
            compact.output = format!("[earlier output omitted]\n{}", &v.output[start..]);
            serde_json::to_string(&compact)
        })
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
        Some(text) => {
            // The comparison that a refusal without one put off has now been made.
            conn.execute(
                "DELETE FROM staging_refusals WHERE check_name = ?1 AND ticket = ?2",
                [check.as_str(), ticket.as_str()],
            )?;
            conn.execute(
                &format!("UPDATE staging_comparisons SET verdict = ?6 WHERE {row}"),
                params![key[0], key[1], key[2], key[3], key[4], text],
            )?
        }
        None => conn.execute(&format!("DELETE FROM staging_comparisons WHERE {row}"), key)?,
    };
    Ok(())
}

fn look(
    conn: &Connection,
    place: Place,
    os: Os,
    ticket: &TicketId,
    check: &CheckName,
    now: Timestamp,
) -> Result<KnownCheck> {
    let mut runs: Vec<ComparisonRun> = conn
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
            let verdict: Option<ComparedCheck> = verdict
                .map(|text| serde_json::from_str(&text))
                .transpose()
                .map_err(|e| StoreError::Invalid(e.to_string()))?;
            let superseded = match verdict.as_ref().and_then(|v| v.failed_key.as_ref()) {
                Some(key) if place == Place::Cloud => fleet_failed(conn, key)?,
                _ => false,
            };
            Ok(ComparisonRun {
                commit: parse("commit_sha", &commit)?,
                ticket: parse("ticket", &ticket)?,
                verdict,
                superseded,
            })
        })
        .collect::<Result<_>>()?;
    let last = last_regression(conn, check)?;
    let open = last.as_ref().is_some_and(|last| last.open);
    // A comparison must never reopen a closed regression for an express landing.
    if last.is_some() && !open {
        for verdict in runs.iter_mut().filter_map(|run| run.verdict.as_mut()) {
            verdict.express = None;
        }
    }
    let repairs = last.as_ref().map_or_else(Vec::new, |l| l.landed.clone());
    let refused = conn
        .prepare_cached(
            "SELECT 1 FROM staging_refusals WHERE check_name = ?1 AND ticket = ?2 AND at >= ?3",
        )?
        .exists(params![
            check.as_str(),
            ticket.as_str(),
            now.plus_seconds(-KEPT_S).to_string()
        ])?;
    let verified = verified(conn, os, check, now)?;
    let failures = if open {
        failures(conn, os, check, &verified, now)?
    } else {
        Vec::new()
    };
    Ok(KnownCheck {
        check: check.clone(),
        // A regression whose commit is not known says nothing about `staging`.
        regression: last.filter(|last| last.open).and_then(|last| {
            Some(KnownRegression {
                ticket: last.ticket,
                fails_at: last.fails_at?,
                failures,
                repairs: last.landed,
            })
        }),
        runs,
        passes: passes(conn, place, os, check, now)?,
        repairs,
        verified,
        disputed: open || failed_lately(conn, check, now)?,
        refused,
    })
}

/// Whether a landing's comparison or a tip round, on any kind of machine, saw `check` fail on
/// `staging` in the last [`DISPUTED_S`] seconds.
fn failed_lately(conn: &Connection, check: &CheckName, now: Timestamp) -> Result<bool> {
    let since = now.plus_seconds(-DISPUTED_S).to_string();
    Ok(conn
        .prepare_cached(
            "SELECT 1 FROM staging_comparisons
             WHERE check_name = ?1 AND began_at >= ?2 AND verdict IS NOT NULL
               AND json_extract(verdict, '$.outcome') = 'fail'
             UNION ALL
             SELECT 1 FROM results r JOIN records b ON b.id = r.record AND b.machine = r.machine
             WHERE r.check_name = ?1 AND r.at >= ?2 AND r.outcome = 'fail' AND b.class = 'tip'",
        )?
        .exists([check.as_str(), &since])?)
}

/// Where fleet machines saw `check` fail on `staging` in the last [`KEPT_S`] seconds, each commit
/// once: in a landing's comparison, a tip or train round, the recorded failure of a tip, or one
/// of `verified`. A result with no platform holds on every operating system.
fn failures(
    conn: &Connection,
    os: Os,
    check: &CheckName,
    verified: &[VerifiedRun],
    now: Timestamp,
) -> Result<Vec<Commit>> {
    let rows = conn
        .prepare_cached(
            "SELECT commit_sha FROM (
                 SELECT commit_sha, began_at AS at FROM staging_comparisons
                 WHERE check_name = ?1 AND place = 'fleet' AND began_at >= ?3
                   AND json_extract(verdict, '$.outcome') = 'fail'
                   AND coalesce(json_extract(verdict, '$.platform'), ?2) = ?2
                 UNION ALL
                 SELECT b.commit_sha, r.at
                 FROM results r JOIN records b ON b.id = r.record AND b.machine = r.machine
                 WHERE r.check_name = ?1 AND r.platform IN ('', ?2) AND r.outcome = 'fail'
                   AND r.at >= ?3 AND r.machine NOT GLOB 'cloud-*' AND b.class = 'tip'
                 UNION ALL
                 SELECT t.commit_sha, coalesce(t.verified, t.seen)
                 FROM tips t, json_each(
                     coalesce(json_extract(t.failure, '$.checks'), t.observed_failures)) f
                 WHERE t.state != 'verified' AND coalesce(t.verified, t.seen) >= ?3
                   AND json_extract(f.value, '$.check') = ?1
                   AND coalesce(json_extract(f.value, '$.platform'), ?2) = ?2
             ) WHERE commit_sha IS NOT NULL
             GROUP BY commit_sha ORDER BY max(at) DESC LIMIT ?4",
        )?
        .query_map(
            params![
                check.as_str(),
                os.as_str(),
                now.plus_seconds(-KEPT_S).to_string(),
                FAILURES,
            ],
            |row| row.get::<_, String>(0),
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut failures: Vec<Commit> = rows
        .iter()
        .map(|commit| parse("commit", commit))
        .collect::<Result<_>>()?;
    for run in verified {
        if run.outcome == Outcome::Fail && !failures.contains(&run.commit) {
            failures.push(run.commit.clone());
        }
    }
    Ok(failures)
}

/// Where `check` passed on `staging` in the last [`KEPT_S`] seconds, each commit once, newest
/// first. A container's result says nothing to a fleet machine. A fleet machine's does count for
/// a container: a check that fails only there costs the landing one retry.
fn passes(
    conn: &Connection,
    place: Place,
    os: Os,
    check: &CheckName,
    now: Timestamp,
) -> Result<Vec<StagingPass>> {
    let rows = conn
        .prepare_cached(
            "SELECT commit_sha, at, gated_base FROM (
                 SELECT CASE b.class WHEN 'tip' THEN b.commit_sha
                          ELSE json_extract(t.landed, '$.commits[#-1]') END AS commit_sha, r.at AS at,
                        CASE b.class WHEN 'land' THEN json_extract(t.landed, '$.gated_base')
                          END AS gated_base
                 FROM results r JOIN records b ON b.id = r.record AND b.machine = r.machine
                 LEFT JOIN tickets t ON t.id = b.ticket AND t.landed_at >= r.at
                 WHERE r.check_name = ?1 AND r.platform IN ('', ?2) AND r.outcome = 'pass'
                   AND r.at >= ?3 AND (?4 = 'cloud' OR r.machine NOT GLOB 'cloud-*')
                   AND (b.class = 'tip' OR (b.class = 'land' AND b.verb = 'land'))
                 UNION ALL
                 SELECT commit_sha, began_at, NULL FROM staging_comparisons
                 WHERE check_name = ?1 AND os = ?2 AND began_at >= ?3
                   AND (?4 = 'cloud' OR place = ?4)
                   AND json_extract(verdict, '$.outcome') = 'pass'
             ) WHERE commit_sha IS NOT NULL ORDER BY at DESC",
        )?
        .query_map(
            params![
                check.as_str(),
                os.as_str(),
                now.plus_seconds(-KEPT_S).to_string(),
                place.as_str(),
            ],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                ))
            },
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut passes: Vec<StagingPass> = Vec::new();
    for (commit, at, gated_base) in rows {
        if passes.len() == PASSES {
            break;
        }
        if passes.iter().all(|pass| pass.commit.as_str() != commit) {
            passes.push(StagingPass {
                commit: parse("commit", &commit)?,
                at: parse("time", &at)?,
                gated_base: gated_base
                    .map(|base| parse("gated base", &base))
                    .transpose()?,
            });
        }
    }
    Ok(passes)
}

/// The runs of `check` that fleet machines made in the last [`KEPT_S`] seconds under a request to
/// verify its failure, newest first.
fn verified(
    conn: &Connection,
    os: Os,
    check: &CheckName,
    now: Timestamp,
) -> Result<Vec<VerifiedRun>> {
    let rows = conn
        .prepare_cached(
            "SELECT b.commit_sha, r.hash, r.outcome = 'pass'
             FROM results r JOIN records b ON b.id = r.record AND b.machine = r.machine
             JOIN tickets t ON t.id = b.ticket
             WHERE r.check_name = ?1 AND r.platform IN ('', ?2) AND r.at >= ?3
               AND r.outcome IN ('pass', 'fail') AND r.machine NOT GLOB 'cloud-*'
               AND b.verb = 'test' AND b.family = ?4 AND b.commit_sha IS NOT NULL
               AND t.created_by = 'ignite-upkeep' AND json_extract(t.metadata, ?5) IS NOT NULL
             ORDER BY r.at DESC, r.record DESC LIMIT ?6",
        )?
        .query_map(
            params![
                check.as_str(),
                os.as_str(),
                now.plus_seconds(-KEPT_S).to_string(),
                check.family(),
                format!("$.{VERIFICATION_KEY}"),
                VERIFIED,
            ],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, bool>(2)?,
                ))
            },
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    // A run whose commit or hash can't be read proves nothing about `staging`.
    Ok(rows
        .into_iter()
        .filter_map(|(commit, hash, passed)| {
            Some(VerifiedRun {
                commit: commit.parse().ok()?,
                hash: hash.parse().ok()?,
                outcome: if passed { Outcome::Pass } else { Outcome::Fail },
            })
        })
        .collect())
}

/// The check's last regression.
struct LastRegression {
    ticket: TicketId,
    open: bool,
    fails_at: Option<Commit>,
    /// Every commit the ticket has landed. A ticket that landed more than once keeps only its
    /// last landing, so the others come from its history.
    landed: Vec<Commit>,
}

fn last_regression(conn: &Connection, check: &CheckName) -> Result<Option<LastRegression>> {
    let row = conn
        .prepare_cached(
            "SELECT r.ticket, r.first_bad, t.status != 'closed' AND r.state IN (?2, ?3)
             FROM regressions r JOIN tickets t ON t.id = r.ticket WHERE r.check_name = ?1",
        )?
        .query_row(params![check.as_str(), tips::OPEN, tips::REOPENED], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, bool>(2)?,
            ))
        })
        .optional()?;
    let Some((ticket, fails_at, open)) = row else {
        return Ok(None);
    };
    let landed = conn
        .prepare_cached(
            "SELECT c.value FROM tickets t, json_each(t.landed, '$.commits') c
             WHERE t.id = ?1 AND t.landed IS NOT NULL
             UNION
             SELECT c.value FROM history h, json_each(h.change, '$.landed[1].commits') c
             WHERE h.ticket = ?1 AND json_type(h.change, '$.landed[1]') = 'object'",
        )?
        .query_map([&ticket], |row| row.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(Some(LastRegression {
        ticket: parse("ticket", &ticket)?,
        open,
        fails_at: fails_at.parse().ok(),
        landed: landed
            .iter()
            .map(|commit| parse("commit", commit))
            .collect::<Result<_>>()?,
    }))
}

#[cfg(test)]
#[path = "staging_comparisons_tests.rs"]
mod tests;
