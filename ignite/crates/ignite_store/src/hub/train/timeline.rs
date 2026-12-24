//! What the dashboard shows of a train's history: when it entered each phase and generation,
//! every verification round, and its evidence counted by platform and check family.
//!
//! The evidence itself lists every required check of a platform, which is hundreds of thousands
//! of keys and over 100 MB of JSON, so each save also writes a summary that a page can read.
//! The full evidence is read only to list the checks of one family.

use std::collections::BTreeMap;

use ignite_core::config::Os;
use ignite_core::ids::Commit;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{
    Evidence, Operation, Phase, Pin, Record, RoundOutcome, TrainId,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};

use super::{decode, json, list, sql_id};
use crate::hub::results::parse;
use crate::{Result, StoreError};

#[cfg(test)]
#[path = "timeline_tests.rs"]
mod tests;

/// How many checks without a verdict each family's summary keeps as examples.
const MISSING_EXAMPLES: usize = 20;

/// Records that `record` is in its current phase and generation from `now`, unless the log
/// already says so.
pub(super) fn note_phase(tx: &Connection, record: &Record, now: Timestamp) -> Result<()> {
    let train = sql_id(record.pin.train.0)?;
    let phase = phase_name(record.phase);
    let last: Option<(i64, String)> = tx
        .query_row(
            "SELECT generation, phase FROM train_phases WHERE train=?1
             ORDER BY at DESC, generation DESC LIMIT 1",
            [train],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    if last == Some((sql_id(record.pin.generation)?, phase.to_owned())) {
        return Ok(());
    }
    tx.execute(
        "INSERT OR IGNORE INTO train_phases(train,generation,phase,at) VALUES(?1,?2,?3,?4)",
        params![
            train,
            sql_id(record.pin.generation)?,
            phase,
            now.to_string()
        ],
    )?;
    Ok(())
}

/// The name a phase has in storage and on the wire.
pub fn phase_name(phase: Phase) -> &'static str {
    match phase {
        Phase::Preparing => "preparing",
        Phase::Verifying => "verifying",
        Phase::Repairing => "repairing",
        Phase::Promoting => "promoting",
        Phase::Reconciling => "reconciling",
        Phase::Complete => "complete",
    }
}

const PHASES: [Phase; 6] = [
    Phase::Preparing,
    Phase::Verifying,
    Phase::Repairing,
    Phase::Promoting,
    Phase::Reconciling,
    Phase::Complete,
];

fn invalid(what: &str, value: &str) -> StoreError {
    StoreError::Invalid(format!("train {what}: {value:?}"))
}

/// Keeps `round` in the log of every round.
pub(super) fn note_round(tx: &Connection, round: &RoundOutcome) -> Result<()> {
    tx.execute(
        "INSERT OR REPLACE INTO train_round_log(train,generation,platform,ended_at,outcome_json)
         VALUES(?1,?2,?3,?4,?5)",
        params![
            sql_id(round.pin.train.0)?,
            sql_id(round.pin.generation)?,
            round.platform.as_str(),
            round.ended_at.to_string(),
            json(round)?
        ],
    )?;
    Ok(())
}

fn count_by_family(keys: &[ResultKey]) -> BTreeMap<String, i64> {
    let mut counts: BTreeMap<String, i64> = BTreeMap::new();
    for key in keys {
        let family = key.check.family();
        // There are hundreds of thousands of keys in a few dozen families, so the name is
        // copied only for a new one.
        if let Some(count) = counts.get_mut(family) {
            *count += 1;
        } else {
            counts.insert(family.to_owned(), 1);
        }
    }
    counts
}

/// How many keys of each family the stored summary of `report`'s platform counts as deferred.
fn stored_deferrals(tx: &Connection, report: &Evidence) -> Result<BTreeMap<String, i64>> {
    Ok(tx
        .prepare(
            "SELECT family, deferred FROM train_family_verdicts
             WHERE train=?1 AND generation=?2 AND platform=?3 AND deferred>0",
        )?
        .query_map(
            params![
                sql_id(report.pin.train.0)?,
                sql_id(report.pin.generation)?,
                report.platform.as_str()
            ],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?
        .collect::<rusqlite::Result<_>>()?)
}

/// Replaces the summary of `report`'s platform and generation with one counted from it and from
/// the keys the platform `deferred`, or with the deferred counts it had when that is `None`.
pub(super) fn summarize(
    tx: &Connection,
    report: &Evidence,
    deferred: Option<&[ResultKey]>,
) -> Result<()> {
    let pin = &report.pin;
    let deferrals = match deferred {
        Some(keys) => count_by_family(keys),
        None => stored_deferrals(tx, report)?,
    };
    let key = params![
        sql_id(pin.train.0)?,
        sql_id(pin.generation)?,
        report.platform.as_str()
    ];
    tx.execute(
        "INSERT OR REPLACE INTO train_evidence_counts
         (train,generation,platform,head,listing_complete,required,passed,failed_json)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
        params![
            sql_id(pin.train.0)?,
            sql_id(pin.generation)?,
            report.platform.as_str(),
            pin.head.as_str(),
            report.listing_complete,
            report.required.len() as i64,
            report.passed.len() as i64,
            json(&report.failed)?
        ],
    )?;
    // The deferred counts are written apart, only when there are some, because the migration
    // that summarized older evidence ran before their columns existed.
    if !deferrals.is_empty() {
        tx.execute(
            "UPDATE train_evidence_counts SET deferred=?4
             WHERE train=?1 AND generation=?2 AND platform=?3",
            params![
                sql_id(pin.train.0)?,
                sql_id(pin.generation)?,
                report.platform.as_str(),
                deferrals.values().sum::<i64>()
            ],
        )?;
    }
    tx.execute(
        "DELETE FROM train_family_verdicts WHERE train=?1 AND generation=?2 AND platform=?3",
        key,
    )?;
    let passed: std::collections::HashSet<&ResultKey> = report.passed.iter().collect();
    let failed: std::collections::HashSet<&ResultKey> = report.failed.iter().collect();
    let mut families: BTreeMap<&str, FamilyCount> = BTreeMap::new();
    for key in &report.required {
        let family = families.entry(key.check.family()).or_default();
        family.required += 1;
        if passed.contains(key) {
            family.passed += 1;
        } else if failed.contains(key) {
            family.failed += 1;
        } else if family.missing.len() < MISSING_EXAMPLES {
            family.missing.push(key.check.as_str().to_owned());
        }
    }
    for (family, count) in &deferrals {
        families.entry(family).or_default().deferred = *count;
    }
    let mut insert = tx.prepare(
        "INSERT INTO train_family_verdicts
         (train,generation,platform,family,required,passed,failed,missing_json)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
    )?;
    for (family, count) in families {
        insert.execute(params![
            sql_id(pin.train.0)?,
            sql_id(pin.generation)?,
            report.platform.as_str(),
            family,
            count.required,
            count.passed,
            count.failed,
            json(&count.missing)?
        ])?;
        if count.deferred > 0 {
            tx.execute(
                "UPDATE train_family_verdicts SET deferred=?5
                 WHERE train=?1 AND generation=?2 AND platform=?3 AND family=?4",
                params![
                    sql_id(pin.train.0)?,
                    sql_id(pin.generation)?,
                    report.platform.as_str(),
                    family,
                    count.deferred
                ],
            )?;
        }
    }
    Ok(())
}

#[derive(Default)]
struct FamilyCount {
    required: i64,
    passed: i64,
    failed: i64,
    deferred: i64,
    missing: Vec<String>,
}

/// Summarizes the evidence and copies the rounds stored before the summaries existed. Run once,
/// by the migration that adds the tables.
pub(crate) fn backfill(tx: &Transaction<'_>) -> Result<()> {
    let keys: Vec<(i64, i64, String)> = {
        let mut query = tx.prepare("SELECT train, generation, platform FROM train_evidence")?;
        query
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
            .collect::<std::result::Result<_, _>>()?
    };
    // One row at a time: each is over 100 MB of JSON.
    for (train, generation, platform) in keys {
        let text: String = tx.query_row(
            "SELECT evidence_json FROM train_evidence
             WHERE train=?1 AND generation=?2 AND platform=?3",
            params![train, generation, platform],
            |row| row.get(0),
        )?;
        let report: Evidence = decode(&text)?;
        summarize(tx, &report, Some(&report.deferred))?;
    }
    tx.execute(
        "INSERT OR IGNORE INTO train_round_log(train,generation,platform,ended_at,outcome_json)
         SELECT train,generation,platform,ended_at,outcome_json FROM train_rounds",
        [],
    )?;
    Ok(())
}

/// One train for the list of trains.
#[derive(Clone, Debug)]
pub struct Summary {
    pub record: Record,
    /// The landing groups the cut carried, and the tickets in them.
    pub groups: usize,
    pub tickets: usize,
    /// Landing groups this train deferred.
    pub deferred: usize,
    /// Repair tickets filed for this train.
    pub repairs: usize,
    /// Distinct checks that failed in any generation on any platform.
    pub failed_checks: usize,
    /// When `master` moved to the train's head, and when the train finished reconciling.
    pub shipped_at: Option<Timestamp>,
    pub completed_at: Option<Timestamp>,
    /// Each phase the train entered, oldest first (see [`phases`]).
    pub phases: Vec<PhaseEntry>,
    /// The staging adaptations it owes or left to the next train, one sentence each.
    pub owes: Vec<String>,
}

/// Every train the hub has kept, newest first.
pub fn summaries(conn: &Connection) -> Result<Vec<Summary>> {
    let records: Vec<Record> = list(
        conn,
        "SELECT record_json FROM train_records ORDER BY id DESC",
        [],
    )?;
    records
        .into_iter()
        .map(|record| summary(conn, record))
        .collect()
}

fn summary(conn: &Connection, record: Record) -> Result<Summary> {
    let id = record.pin.train;
    let train = sql_id(id.0)?;
    let (groups, tickets) = conn.query_row(
        "SELECT COUNT(*), COALESCE(SUM(json_array_length(group_json,'$.tickets')),0)
         FROM train_groups WHERE train=?1",
        [train],
        |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)),
    )?;
    let deferred: i64 = conn.query_row(
        "SELECT COUNT(*) FROM train_dispositions WHERE train=?1",
        [train],
        |row| row.get(0),
    )?;
    let repairs: i64 = conn.query_row(
        "SELECT COUNT(*) FROM train_repairs WHERE train=?1",
        [train],
        |row| row.get(0),
    )?;
    let failed: Vec<Vec<ResultKey>> = list(
        conn,
        "SELECT failed_json FROM train_evidence_counts WHERE train=?1",
        [train],
    )?;
    let failed_checks = failed
        .iter()
        .flatten()
        .map(|key| (&key.check, &key.platform))
        .collect::<std::collections::HashSet<_>>()
        .len();
    let phases = phases(conn, &record)?;
    let entered = |phase: Phase| phases.iter().find(|e| e.phase == phase).map(|e| e.at);
    Ok(Summary {
        shipped_at: entered(Phase::Reconciling),
        completed_at: entered(Phase::Complete),
        groups: groups as usize,
        tickets: tickets as usize,
        deferred: deferred as usize,
        repairs: repairs as usize,
        failed_checks,
        phases,
        owes: record.owed_lines(super::dispositions(conn, record.pin.train)?.iter()),
        record,
    })
}

/// One change of phase or generation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhaseEntry {
    pub generation: u64,
    pub phase: Phase,
    pub at: Timestamp,
    /// Whether the time was read from the Git journal because the train ran before the hub
    /// logged phases. Such a train's repairing phases are not known.
    pub inferred: bool,
}

/// Each phase and generation `record` entered, oldest first. A train that ran before the hub
/// logged phases gets them from its Git journal: it verified from the cut's push, reconciled
/// from the promotion and completed with the reconciliation.
pub fn phases(conn: &Connection, record: &Record) -> Result<Vec<PhaseEntry>> {
    let train = sql_id(record.pin.train.0)?;
    let mut query = conn.prepare(
        "SELECT generation, phase, at FROM train_phases WHERE train=?1 ORDER BY at, generation",
    )?;
    let logged = query
        .query_map([train], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    if !logged.is_empty() {
        return logged
            .into_iter()
            .map(|(generation, phase, at)| {
                Ok(PhaseEntry {
                    generation: generation as u64,
                    phase: PHASES
                        .into_iter()
                        .find(|known| phase_name(*known) == phase)
                        .ok_or_else(|| invalid("phase", &phase))?,
                    at: parse("train phase", &at)?,
                    inferred: false,
                })
            })
            .collect();
    }
    let (effects, _) = super::entries(conn, record.pin.train)?;
    let mut entries = vec![PhaseEntry {
        generation: 1,
        phase: Phase::Preparing,
        at: record.started_at,
        inferred: true,
    }];
    for effect in &effects {
        let Some(at) = effect.finalized_at else {
            continue;
        };
        let phase = match effect.intent.operation {
            Operation::Cut => Phase::Verifying,
            Operation::Promote => Phase::Reconciling,
            Operation::Reconcile => Phase::Complete,
            _ => continue,
        };
        entries.push(PhaseEntry {
            generation: effect.intent.lease.pin.generation,
            phase,
            at,
            inferred: true,
        });
    }
    entries.sort_by_key(|entry| entry.at);
    Ok(entries)
}

/// Every round of `train` that the hub kept, oldest first. Before the hub logged every round
/// it kept only the last one for each platform and generation.
pub fn rounds(conn: &Connection, train: TrainId) -> Result<Vec<RoundOutcome>> {
    let mut rounds: Vec<RoundOutcome> = list(
        conn,
        "SELECT outcome_json FROM train_round_log WHERE train=?1
         UNION SELECT outcome_json FROM train_rounds WHERE train=?1",
        [sql_id(train.0)?],
    )?;
    rounds.sort_by(|a, b| {
        (a.started_at, a.platform.as_str()).cmp(&(b.started_at, b.platform.as_str()))
    });
    rounds.dedup_by(|a, b| a.platform == b.platform && a.pin == b.pin && a.ended_at == b.ended_at);
    Ok(rounds)
}

/// One platform's evidence for one generation, counted.
#[derive(Clone, Debug)]
pub struct EvidenceCounts {
    pub generation: u64,
    pub platform: Os,
    pub head: Commit,
    pub listing_complete: bool,
    pub required: u64,
    pub passed: u64,
    pub failed: Vec<ResultKey>,
    /// Listed checks past the `[train] verify_minutes` budget, which run after `master` moves.
    pub deferred: u64,
    pub families: Vec<FamilyVerdicts>,
}

/// One check family's evidence on one platform in one generation.
#[derive(Clone, Debug)]
pub struct FamilyVerdicts {
    pub family: String,
    pub required: u64,
    pub passed: u64,
    pub failed: u64,
    /// The family's listed checks that are not obligations (see [`EvidenceCounts::deferred`]).
    pub deferred: u64,
    /// Up to 20 of the family's checks that have no verdict.
    pub missing: Vec<String>,
}

impl FamilyVerdicts {
    pub fn without_verdict(&self) -> u64 {
        self.required.saturating_sub(self.passed + self.failed)
    }
}

/// The summaries of `train`'s evidence, newest generation first and then by platform.
pub fn evidence_counts(conn: &Connection, train: TrainId) -> Result<Vec<EvidenceCounts>> {
    let id = sql_id(train.0)?;
    let mut query = conn.prepare(
        "SELECT generation, platform, head, listing_complete, required, passed, failed_json,
                deferred
         FROM train_evidence_counts WHERE train=?1 ORDER BY generation DESC, platform",
    )?;
    let rows = query
        .query_map([id], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, bool>(3)?,
                row.get::<_, i64>(4)?,
                row.get::<_, i64>(5)?,
                row.get::<_, String>(6)?,
                row.get::<_, i64>(7)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut families = conn.prepare(
        "SELECT family, required, passed, failed, missing_json, deferred FROM train_family_verdicts
         WHERE train=?1 AND generation=?2 AND platform=?3 ORDER BY family",
    )?;
    let mut out = Vec::new();
    for (generation, platform, head, listing_complete, required, passed, failed, deferred) in rows {
        let Some(os) = [Os::Macos, Os::Linux, Os::Windows]
            .into_iter()
            .find(|os| os.as_str() == platform)
        else {
            continue;
        };
        let family_rows = families
            .query_map(params![id, generation, platform], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, i64>(5)?,
                ))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        out.push(EvidenceCounts {
            generation: generation as u64,
            platform: os,
            head: Commit::new(&head).map_err(|_| invalid("head", &head))?,
            listing_complete,
            required: required as u64,
            passed: passed as u64,
            failed: decode(&failed)?,
            deferred: deferred as u64,
            families: family_rows
                .into_iter()
                .map(|(family, required, passed, failed, missing, deferred)| {
                    Ok(FamilyVerdicts {
                        family,
                        required: required as u64,
                        passed: passed as u64,
                        failed: failed as u64,
                        deferred: deferred as u64,
                        missing: decode(&missing)?,
                    })
                })
                .collect::<Result<_>>()?,
        });
    }
    Ok(out)
}

/// A check's verdict in a train's evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Verdict {
    Failed,
    Missing,
    Passed,
}

/// Every check of `family` that `pin`'s evidence on `platform` requires, with its verdict,
/// failures first, then checks without a verdict, then passes, each by name. This reads the
/// platform's whole evidence.
pub fn family_checks(
    conn: &Connection,
    pin: &Pin,
    platform: Os,
    family: &str,
) -> Result<Vec<(ResultKey, Verdict)>> {
    let Some(evidence) = super::progress::stored(conn, pin, platform)? else {
        return Ok(Vec::new());
    };
    let passed: std::collections::HashSet<&ResultKey> = evidence.passed.iter().collect();
    let failed: std::collections::HashSet<&ResultKey> = evidence.failed.iter().collect();
    let mut checks: Vec<(ResultKey, Verdict)> = evidence
        .required
        .iter()
        .filter(|key| key.check.family() == family)
        .map(|key| {
            let verdict = if failed.contains(key) {
                Verdict::Failed
            } else if passed.contains(key) {
                Verdict::Passed
            } else {
                Verdict::Missing
            };
            (key.clone(), verdict)
        })
        .collect();
    checks.sort_by(|a, b| (a.1, a.0.check.as_str()).cmp(&(b.1, b.0.check.as_str())));
    Ok(checks)
}
