//! Audited retirements of deleted regression checks, and verified-tip absence queries.

use rusqlite::{Connection, OptionalExtension, params};

use ignite_core::ids::Commit;
use ignite_core::time::Timestamp;

use crate::hub::results::parse;
use crate::{Result, StoreError};

use ignite_core::protocol::hub::retired::{self, Page};
use std::collections::{BTreeMap, BTreeSet};

/// One audited check retirement.
#[derive(Clone, Copy, Debug)]
pub struct Retirement<'a> {
    pub check: &'a str,
    pub ticket: &'a str,
    pub commit: &'a str,
    pub actor: &'a str,
    pub machine: &'a str,
    pub note: &'a str,
    /// Where the authoritative listing confirmed the deletion (`candidate-listing` or
    /// `verified-tip`).
    pub evidence: &'a str,
    pub at: Timestamp,
}

/// Records an audited retirement in `check_retirements`.
pub fn record(conn: &Connection, retirement: &Retirement<'_>) -> Result<()> {
    if super::candidate_round::policy(conn)?.is_some_and(|p| p.family_shares) {
        let check = retirement.check.to_owned();
        let family = check.split_once(':').map_or("", |(f, _)| f);
        save_identities(conn, &identities(conn, family, [&check])?)?;
    }
    record_with_identity(conn, retirement)
}

// Weekly tickets saved identities at filing. A batch of confirmed deletions
// must not read the entire listing again for each individual check.
fn record_with_identity(conn: &Connection, retirement: &Retirement<'_>) -> Result<()> {
    if retirement.evidence == "verified-tip" {
        confirm(conn, retirement.check)?;
    }
    conn.execute(
        "INSERT INTO check_retirements
           (check_name, ticket, commit_sha, actor, machine, note, evidence, at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            retirement.check,
            retirement.ticket,
            retirement.commit,
            retirement.actor,
            retirement.machine,
            retirement.note,
            retirement.evidence,
            retirement.at.to_string(),
        ],
    )?;
    Ok(())
}

/// The commit recorded on the most recent retirement of `check`, if any.
pub fn last_commit(conn: &Connection, check: &str) -> Result<Option<Commit>> {
    let commit: Option<String> = conn
        .query_row(
            "SELECT commit_sha FROM check_retirements
             WHERE check_name = ?1 ORDER BY id DESC LIMIT 1",
            params![check],
            |row| row.get(0),
        )
        .optional()?;
    commit.map(|sha| parse("commit", &sha)).transpose()
}

/// Whether the landing whose last commit is `receipt` retired `check` as deleted, and
/// the check's regression has not reopened since.
pub fn retired_by(conn: &Connection, check: &str, receipt: &Commit) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS (
           SELECT 1 FROM check_retirements c JOIN regressions r ON r.check_name = c.check_name
           WHERE c.check_name = ?1 AND c.commit_sha = ?2
             AND r.state = 'retired')",
        params![check, receipt.as_str()],
        |row| row.get(0),
    )?)
}

/// Whether the latest verified tip confirms `check` is absent from a successful authoritative
/// listing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VerifiedAbsence {
    /// Confirmed absent at this latest verified tip.
    Confirmed(Commit),
    /// No tip has been verified yet.
    NoVerifiedTip,
    /// The latest verified tip predates the regression's failing commit.
    PredatesFailure { verified: Commit, first_bad: String },
    /// The latest verified tip did not confirm `check` absent (still listed, or its family's
    /// listing failed, was incomplete, or was skipped/deferred).
    NotConfirmed(Commit),
}

/// Checks whether the latest verified tip positively confirmed `check` absent from a successful
/// authoritative listing, and is not older than `first_bad` when `first_bad` is a known tip.
pub fn latest_verified_absence(
    conn: &Connection,
    check: &str,
    first_bad: &str,
) -> Result<VerifiedAbsence> {
    let tip: Option<(String, String, Option<String>)> = conn
        .query_row(
            "SELECT commit_sha, seen, regression_absences FROM tips
             WHERE state = 'verified' ORDER BY seen DESC, commit_sha DESC LIMIT 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    let Some((commit_sha, seen, absences)) = tip else {
        return Ok(VerifiedAbsence::NoVerifiedTip);
    };
    let commit: Commit = parse("tip", &commit_sha)?;
    let bad_seen: Option<String> = conn
        .query_row(
            "SELECT seen FROM tips WHERE commit_sha = ?1",
            params![first_bad],
            |row| row.get(0),
        )
        .optional()?;
    if let Some(bad_seen) = bad_seen
        && commit_sha != first_bad
        && seen < bad_seen
    {
        return Ok(VerifiedAbsence::PredatesFailure {
            verified: commit,
            first_bad: first_bad.to_owned(),
        });
    }
    let Some(raw) = absences else {
        return Ok(VerifiedAbsence::NotConfirmed(commit));
    };
    let absent: Vec<String> = serde_json::from_str(&raw)
        .map_err(|error| StoreError::Invalid(format!("stored regression absences: {error}")))?;
    if absent.iter().any(|name| name == check) {
        Ok(VerifiedAbsence::Confirmed(commit))
    } else {
        Ok(VerifiedAbsence::NotConfirmed(commit))
    }
}

/// A check a landing retired as deleted that no verified tip has yet confirmed absent: its
/// regression is `retired`, its latest retirement came from a landing's candidate listing, and
/// the check is still switched off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unconfirmed {
    pub check: String,
    pub ticket: String,
    pub first_bad: String,
    pub last_good: String,
    /// The operating system the check failed on, empty for a portable check.
    pub platform: String,
    /// The commit the landing pushed.
    pub commit: String,
    /// When the landing retired it.
    pub at: Timestamp,
}

/// Where a landing's retirement records its evidence: the landing gate's listing of the
/// candidate, which tip verification has not yet checked.
pub const CANDIDATE_LISTING: &str = "candidate-listing";

/// Every retirement by a landing that tip verification has not yet confirmed, by check name.
pub fn unconfirmed(conn: &Connection) -> Result<Vec<Unconfirmed>> {
    let mut select = conn.prepare(
        "SELECT r.check_name, r.ticket, r.first_bad, r.last_good, coalesce(r.platform, ''),
                cr.commit_sha, cr.at
         FROM regressions r
         JOIN checks c ON c.name = r.check_name AND c.state = 'off'
         JOIN check_retirements cr ON cr.id = (
           SELECT id FROM check_retirements WHERE check_name = r.check_name
           ORDER BY at DESC, id DESC LIMIT 1)
         WHERE r.state = 'retired' AND cr.evidence = ?1
         ORDER BY r.check_name",
    )?;
    let rows = select
        .query_map(params![CANDIDATE_LISTING], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    rows.into_iter()
        .map(
            |(check, ticket, first_bad, last_good, platform, commit, at)| {
                Ok(Unconfirmed {
                    check,
                    ticket,
                    first_bad,
                    last_good,
                    platform,
                    commit,
                    at: Timestamp::parse(&at).map_err(|error| {
                        StoreError::Invalid(format!("retired at {at:?}: {error}"))
                    })?,
                })
            },
        )
        .collect()
}

/// Migration step: records the retirements that an audited decision already confirmed. It runs
/// in code because the migration's SQL must stay additive.
pub(super) fn backfill_names(tx: &rusqlite::Transaction<'_>) -> Result<()> {
    tx.execute_batch(
        "INSERT INTO retired_names(check_name,original)
          SELECT DISTINCT r.check_name,r.check_name FROM check_retirements r
          WHERE r.evidence='verified-tip' OR EXISTS (
            SELECT 1 FROM check_state_changes s WHERE s.check_name=r.check_name AND s.at>=r.at
              AND s.actor='ignite-upkeep' AND s.ticket=r.ticket AND s.state='on'
              AND s.note LIKE 'deletion confirmed by a verified tip%');",
    )?;
    Ok(())
}

pub fn confirm(conn: &Connection, check: &str) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO retired_names(check_name,original) VALUES(?1,?1)",
        [check],
    )?;
    Ok(())
}

pub fn renamed(conn: &Connection, pairs: &[(String, String)]) -> Result<()> {
    let mut save = conn.prepare(
        "INSERT OR IGNORE INTO retired_names(check_name,original)
      SELECT ?2,original FROM retired_names WHERE check_name=?1",
    )?;
    for (old, new) in pairs {
        save.execute(params![old, new])?;
    }
    Ok(())
}

pub fn page(conn: &Connection, family: &str, after: &str, limit: usize) -> Result<Page> {
    let mut page = Page::default();
    if !super::candidate_round::policy(conn)?.is_some_and(|p| p.family_shares) {
        return Ok(page);
    }
    let mut query = conn.prepare(
        "SELECT n.check_name,i.identity FROM (
        SELECT check_name,original FROM retired_names WHERE check_name>=?1
          AND check_name<?2 AND check_name>?3 ORDER BY check_name LIMIT ?4
        ) n LEFT JOIN retired_identity i ON i.check_name=n.original ORDER BY n.check_name",
    )?;
    let rows = query.query_map(
        params![
            format!("{family}:"),
            format!("{family};"),
            after,
            i64::try_from(limit).unwrap_or(512) + 1
        ],
        |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?)),
    )?;
    for row in rows {
        let (name, identity) = row?;
        if page.names.len() == limit && !page.names.contains(&name) {
            page.next = page.names.last().cloned();
            break;
        }
        page.names.insert(name);
        page.signatures.extend(identity);
    }
    Ok(page)
}

#[derive(serde::Deserialize)]
struct Listing {
    checks: Vec<Item>,
}

#[derive(serde::Deserialize)]
struct Item {
    check: String,
    #[serde(default)]
    inputs: Vec<String>,
    digest: Option<String>,
    location: Option<String>,
}

type Identities = BTreeMap<String, Vec<String>>;

/// Retrieve only the newest evidence that actually names a deletion
/// target. A digest shared with a second case cannot identify a rename.
pub fn identities<'a>(
    conn: &Connection,
    family: &str,
    checks: impl IntoIterator<Item = &'a String>,
) -> Result<Identities> {
    let mut wanted: BTreeSet<_> = checks.into_iter().cloned().collect();
    let mut found = BTreeMap::new();
    let mut query =
        conn.prepare("SELECT hash FROM listings WHERE family=?1 ORDER BY at DESC LIMIT ?2")?;
    for hash in query.query_map(params![family, super::listings::KEPT], |r| {
        r.get::<_, String>(0)
    })? {
        if wanted.is_empty() {
            break;
        }
        let Some(text) = super::listings::get(conn, family, &hash?)? else {
            continue;
        };
        let Ok(list) = serde_json::from_str::<Listing>(&text) else {
            continue;
        };
        let mut owners = BTreeMap::<String, usize>::new();
        let mut matches = Vec::new();
        for item in list.checks {
            let keys = retired::signatures(
                item.location.as_deref(),
                item.digest.as_deref(),
                &item.inputs,
            );
            for key in &keys {
                *owners.entry(key.clone()).or_default() += 1;
            }
            if wanted.remove(&item.check) {
                matches.push((item.check, keys));
            }
        }
        for (name, mut keys) in matches {
            keys.retain(|k| owners.get(k) == Some(&1));
            found.insert(name, keys);
        }
    }
    Ok(found)
}

pub fn save_identities(conn: &Connection, identities: &Identities) -> Result<()> {
    let mut insert =
        conn.prepare("INSERT OR IGNORE INTO retired_identity(check_name,identity) VALUES(?1,?2)")?;
    for (name, keys) in identities {
        conn.execute(
            "DELETE FROM retired_identity WHERE check_name=?1 AND NOT EXISTS(
            SELECT 1 FROM retired_names WHERE original=?1)",
            [name],
        )?;
        for key in keys {
            insert.execute(params![name, key])?;
        }
    }
    Ok(())
}

/// A weekly ticket has to land before a tip can establish a deletion.
/// Ask about a bounded group on each round. Older clients know this
/// confirmation protocol already.
pub fn pending_batch(conn: &Connection) -> Result<Vec<(String, String, Timestamp)>> {
    if !super::candidate_round::policy(conn)?.is_some_and(|p| p.family_shares) {
        return Ok(vec![]);
    }
    let mut query = conn.prepare(
        "SELECT b.check_name,b.ticket,t.closed_at FROM deletion_batch b
        JOIN tickets t ON t.id=b.ticket WHERE b.settled IS NULL AND t.status='closed'
            AND t.closed_at IS NOT NULL AND json_array_length(t.landed,'$.commits')>0
        ORDER BY b.asked,t.closed_at,b.check_name LIMIT 512",
    )?;
    let rows = query.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, String>(2)?)))?;
    rows.map(|row| {
        let (check, ticket, time) = row?;
        Ok((check, ticket, parse("closed at", &time)?))
    })
    .collect()
}

pub fn settle_batch(
    conn: &Connection,
    name: &str,
    ticket: &str,
    tip: &Commit,
    listed: bool,
    now: Timestamp,
) -> Result<()> {
    let tx = conn.unchecked_transaction()?;
    let status = if listed { "listed" } else { "absent" };
    if tx.execute("UPDATE deletion_batch SET settled=?3 WHERE check_name=?1 AND ticket=?2 AND settled IS NULL",params![name,ticket,status])?>0 && !listed{
        record_with_identity(&tx,&Retirement{check:name,ticket,commit:tip.as_str(),actor:"ignite-upkeep",machine:"hub",
            note:"A verified tip confirmed the deletion from a weekly batch.",evidence:"verified-tip",at:now})?;
    }
    tx.commit()?;
    Ok(())
}
