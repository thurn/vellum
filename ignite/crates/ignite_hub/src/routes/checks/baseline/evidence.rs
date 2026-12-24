//! What the fleet already knows of a check that a cloud landing saw fail on `staging`.
//!
//! A result counts only when a fleet machine recorded it for the exact check, platform and input
//! hash. A worker's own run counts only under a request to verify the failure, because the tree
//! of any other ticket may hold edits that the hash does not cover. Tip rounds and the
//! comparisons of fleet landings run on clean `staging` commits, so they count without one. On
//! 2026-12-24 three landings waited 59 minutes in 6 hours for runs that only a request could
//! start.

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};

use ignite_core::config::Os;
use ignite_core::ids::Commit;
use ignite_core::protocol::hub::{BaselineFailure, ResultKey};
use ignite_store::hub::staging_comparisons;
use ignite_store::{Result, StoreError};

use super::{VERIFICATION_KEY, on_staging};
use crate::upkeep::filing::UPKEEP;

/// Where a fleet result was recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Source {
    /// Under a request to verify the failure, at a commit of `staging`.
    Request,
    /// By a tip round or a landing's comparison, at a commit of `staging`.
    Staging,
    /// Anywhere else, which proves nothing about `staging`.
    Elsewhere,
}

impl Source {
    pub(super) fn on_staging(self) -> bool {
        self != Source::Elsewhere
    }
}

pub(super) struct CachedEvidence {
    pub outcome: String,
    pub machine: String,
    pub source: Source,
}

/// The fleet's result for the report's exact key. A run under a request counts at the reported
/// tip or an earlier commit of `staging`: the key's input hash already says that the check's
/// inputs are the same at both.
pub(super) fn cached_evidence(
    conn: &Connection,
    repo: &Path,
    report: &BaselineFailure,
) -> Result<Option<CachedEvidence>> {
    let row = conn
        .query_row(
            "SELECT r.outcome, r.machine, (
                 SELECT b.commit_sha FROM records b JOIN tickets t ON t.id = b.ticket
                 WHERE b.id = r.record AND b.machine = r.machine AND b.verb = 'test'
                   AND b.family = ?4 AND t.created_by = ?5
                   AND json_extract(t.metadata, ?6) IS NOT NULL
             ), EXISTS (
                 SELECT 1 FROM records b
                 WHERE b.id = r.record AND b.machine = r.machine AND b.verb = 'tip'
                   AND b.family = ?4
             ) FROM results r WHERE r.check_name = ?1 AND r.hash = ?2 AND r.platform = ?3
                  AND r.machine NOT GLOB 'cloud-*'",
            params![
                report.key.check.as_str(),
                report.key.hash.as_str(),
                report.key.platform.map_or("", Os::as_str),
                report.key.check.family(),
                UPKEEP.actor,
                format!("$.{VERIFICATION_KEY}"),
            ],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, bool>(3)?,
                ))
            },
        )
        .optional()?;
    let Some((outcome, machine, commit, tip_round)) = row else {
        return Ok(None);
    };
    let requested = match commit.and_then(|commit| commit.parse::<Commit>().ok()) {
        Some(commit) => on_staging(repo, &commit, &report.baseline)?,
        None => false,
    };
    let source = if requested {
        Source::Request
    } else if tip_round || (outcome == "fail" && compared(conn, repo, report)?) {
        Source::Staging
    } else {
        Source::Elsewhere
    };
    Ok(Some(CachedEvidence {
        outcome,
        machine,
        source,
    }))
}

/// Whether a landing on a fleet machine saw the failure of the report's exact key when it
/// compared the check at the reported commit or an earlier one of `staging`.
fn compared(conn: &Connection, repo: &Path, report: &BaselineFailure) -> Result<bool> {
    for commit in staging_comparisons::fleet_failures(conn, &report.key)? {
        if on_staging(repo, &commit, &report.baseline)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Tip verification also records exact result keys at the commit where the fleet saw them.
pub(super) fn observed_failure(conn: &Connection, report: &BaselineFailure) -> Result<bool> {
    let rows = conn
        .query_row(
            "SELECT observed_failures, json_extract(failure, '$.checks')
             FROM tips WHERE commit_sha = ?1 AND state != 'verified'",
            [report.baseline.as_str()],
            |row| Ok([row.get::<_, Option<String>>(0)?, row.get(1)?]),
        )
        .optional()?;
    for text in rows.into_iter().flatten().flatten() {
        let keys: Vec<ResultKey> =
            serde_json::from_str(&text).map_err(|error| StoreError::Invalid(error.to_string()))?;
        if keys.contains(&report.key) {
            return Ok(true);
        }
    }
    Ok(false)
}
