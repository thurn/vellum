//! Proofs belong to one generation. A deferred landing, in contrast, remains
//! excluded across generations and cuts until a replacement is verified.

use std::collections::HashSet;

use ignite_core::config::Os;
use ignite_core::ids::CheckName;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{
    BranchDisposition, Disposition, Evidence, EvidenceCount, Lease, Operation, Phase, Pin,
    RoundOutcome, TrainId,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};

use super::{authorize, decode, json, list, reject, sql_id};
use crate::Result;

/// Each platform's evidence for `pin`, without the keys it deferred (see [`super::deferred`]).
/// A caller that only asks what failed uses [`failures`], which reads a few hundred bytes.
pub fn evidence(conn: &Connection, pin: &Pin) -> Result<Vec<Evidence>> {
    let reports: Vec<Evidence> = list(
        conn,
        "SELECT evidence_json FROM train_evidence WHERE train=?1 AND generation=?2 ORDER BY platform",
        params![sql_id(pin.train.0)?, sql_id(pin.generation)?],
    )?;
    if reports.iter().any(|report| report.pin != *pin) {
        return Err(reject(
            "the requested head does not match the recorded generation",
        ));
    }
    Ok(reports)
}

/// [`evidence`] with the keys each platform deferred, for the few readers that need them. They
/// can be hundreds of thousands of keys.
pub fn evidence_with_deferred(conn: &Connection, pin: &Pin) -> Result<Vec<Evidence>> {
    let mut reports = evidence(conn, pin)?;
    super::deferred::attach(conn, &mut reports)?;
    Ok(reports)
}

/// The checks that failed on one platform at a generation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failures {
    pub platform: Os,
    pub failed: Vec<ResultKey>,
}

/// What failed on each platform that has reported for `pin`, read from the summary that
/// [`store`] writes with the evidence, so the evidence itself is not read.
pub fn failures(conn: &Connection, pin: &Pin) -> Result<Vec<Failures>> {
    let mut query = conn.prepare_cached(
        "SELECT head, platform, failed_json FROM train_evidence_counts
         WHERE train=?1 AND generation=?2 ORDER BY platform",
    )?;
    let rows = query
        .query_map(
            params![sql_id(pin.train.0)?, sql_id(pin.generation)?],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            },
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    rows.into_iter()
        .map(|(head, platform, failed)| {
            if head != pin.head.as_str() {
                return Err(reject(
                    "the requested head does not match the recorded generation",
                ));
            }
            Ok(Failures {
                platform: decode(&format!("\"{platform}\""))?,
                failed: decode(&failed)?,
            })
        })
        .collect()
}

/// Each platform's evidence for `pin` as counts. SQLite counts the lists, so the hub never
/// decodes the hundreds of thousands of keys a generation requires.
pub fn evidence_counts(conn: &Connection, pin: &Pin) -> Result<Vec<EvidenceCount>> {
    let mut query = conn.prepare(
        "SELECT json_extract(evidence_json,'$.pin'), json_extract(evidence_json,'$.platform'),
                json_extract(evidence_json,'$.listing_complete'),
                json_array_length(evidence_json,'$.required'),
                json_array_length(evidence_json,'$.passed'),
                json_extract(evidence_json,'$.failed')
         FROM train_evidence WHERE train=?1 AND generation=?2 ORDER BY platform",
    )?;
    let rows = query
        .query_map(
            params![sql_id(pin.train.0)?, sql_id(pin.generation)?],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, bool>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, i64>(4)?,
                    row.get::<_, String>(5)?,
                ))
            },
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut counts = Vec::with_capacity(rows.len());
    for (shown_pin, platform, listing_complete, required, passed, failed) in rows {
        let count = EvidenceCount {
            pin: decode(&shown_pin)?,
            platform: decode(&format!("\"{platform}\""))?,
            listing_complete,
            required: usize::try_from(required).unwrap_or(0),
            passed: usize::try_from(passed).unwrap_or(0),
            failed: decode(&failed)?,
        };
        if count.pin != *pin {
            return Err(reject(
                "the requested head does not match the recorded generation",
            ));
        }
        counts.push(count);
    }
    Ok(counts)
}

/// The checks that were obligations of `platform` in a generation of `pin`'s train before
/// `pin`'s, which stay obligations in every later generation. A generation that deferred no
/// check required everything it listed, which can be hundreds of thousands of checks, so only
/// its failures are read.
pub fn earlier_obligations(conn: &Connection, pin: &Pin, platform: Os) -> Result<Vec<CheckName>> {
    let names: Vec<String> = conn
        .prepare(
            "SELECT json_extract(k.value,'$.check') FROM train_evidence_counts c
                 CROSS JOIN train_evidence e USING (train, generation, platform),
                 json_each(e.evidence_json,'$.required') k
             WHERE c.train=?1 AND c.generation<?2 AND c.platform=?3 AND c.deferred>0
             UNION
             SELECT json_extract(k.value,'$.check') FROM train_evidence_counts c,
                 json_each(c.failed_json) k
             WHERE c.train=?1 AND c.generation<?2 AND c.platform=?3
             ORDER BY 1",
        )?
        .query_map(
            params![
                sql_id(pin.train.0)?,
                sql_id(pin.generation)?,
                platform.as_str()
            ],
            |row| row.get(0),
        )?
        .collect::<std::result::Result<_, _>>()?;
    names
        .iter()
        .map(|name| {
            CheckName::new(name)
                .map_err(|_| reject("an earlier train obligation has an invalid check name"))
        })
        .collect()
}

/// The checks that failed on `platform` in a generation of `pin`'s train before `pin`'s.
pub fn earlier_failures(conn: &Connection, pin: &Pin, platform: Os) -> Result<Vec<CheckName>> {
    let names: Vec<String> = conn
        .prepare(
            "SELECT DISTINCT json_extract(k.value,'$.check') FROM train_evidence_counts c,
                 json_each(c.failed_json) k
             WHERE c.train=?1 AND c.generation<?2 AND c.platform=?3
             ORDER BY 1",
        )?
        .query_map(
            params![
                sql_id(pin.train.0)?,
                sql_id(pin.generation)?,
                platform.as_str()
            ],
            |row| row.get(0),
        )?
        .collect::<std::result::Result<_, _>>()?;
    names
        .iter()
        .map(|name| {
            CheckName::new(name)
                .map_err(|_| reject("an earlier train failure has an invalid check name"))
        })
        .collect()
}

/// An attempt can fail before claiming a lease, or finish after evidence
/// has advanced the phase. The caller authenticates the canonical platform.
/// This record grants no authority and never changes a verdict.
pub fn save_round(tx: &Transaction<'_>, round: &RoundOutcome) -> Result<()> {
    let pin = &round.pin;
    if round.ended_at < round.started_at
        || super::record(tx, pin.train)?.is_none_or(|r| r.pin != *pin)
    {
        return Err(reject("invalid train round times or pin"));
    }
    // A failed claim never supplied the daemon with the previous evidence.
    // A lost reply may also have left it unsure whether a write succeeded.
    let mut stored = round.clone();
    if round.error.is_some() {
        stored.verdicts = tx.query_row(
            "SELECT json_array_length(evidence_json,'$.passed') + json_array_length(evidence_json,'$.failed')
             FROM train_evidence WHERE train=?1 AND generation=?2 AND platform=?3",
            params![sql_id(pin.train.0)?, sql_id(pin.generation)?, round.platform.as_str()],
            |row| row.get::<_, i64>(0),
        ).optional()?.unwrap_or(0) as usize;
    }
    tx.execute(
        "INSERT INTO train_rounds(train,generation,platform,ended_at,outcome_json)
         VALUES(?1,?2,?3,?4,?5)
         ON CONFLICT(train,generation,platform) DO UPDATE SET
            ended_at=excluded.ended_at, outcome_json=excluded.outcome_json
         WHERE excluded.ended_at >= train_rounds.ended_at",
        params![
            sql_id(pin.train.0)?,
            sql_id(pin.generation)?,
            round.platform.as_str(),
            round.ended_at.to_string(),
            json(&stored)?
        ],
    )?;
    super::timeline::note_round(tx, &stored)
}

/// Each host submits a cumulative snapshot. An out-of-order retry cannot erase
/// an obligation or a verdict, or combine results from two different policies.
pub fn save_evidence(
    tx: &Transaction<'_>,
    lease: &Lease,
    report: &Evidence,
    now: Timestamp,
) -> Result<()> {
    let (mut train, operation) = authorize(tx, lease, now)?;
    if train.phase != Phase::Verifying
        || report.pin != train.pin
        || operation != Operation::Verify(report.platform)
    {
        return Err(reject(
            "the evidence is for a different verifier or train head",
        ));
    }
    let required: HashSet<_> = report.required.iter().collect();
    let passed: HashSet<_> = report.passed.iter().collect();
    let failed: HashSet<_> = report.failed.iter().collect();
    if !passed.is_subset(&required) || !failed.is_subset(&required) || !passed.is_disjoint(&failed)
    {
        return Err(reject("the train evidence has inconsistent verdicts"));
    }
    let pin = &report.pin;
    let platform = report.platform.as_str();
    let prior = tx
        .query_row(
            "SELECT evidence_json FROM train_evidence
             WHERE train=?1 AND generation=?2 AND platform=?3",
            params![sql_id(pin.train.0)?, sql_id(pin.generation)?, platform],
            |row| row.get::<_, String>(0),
        )
        .optional()?;
    let mut previous = 0;
    if let Some(text) = prior {
        let old: Evidence = decode(&text)?;
        previous = old.passed.len() + old.failed.len();
        if old.policy_hash != report.policy_hash
            || (old.listing_complete && !report.listing_complete)
            || old.required.iter().any(|k| !required.contains(k))
            || old.passed.iter().any(|k| !passed.contains(k))
            || old.failed.iter().any(|k| !failed.contains(k))
        {
            return Err(reject("the report would replace earlier train evidence"));
        }
    }
    store(tx, report, previous, now)?;
    // The repair window starts at the first failure, or with `[train] repair_after_verdicts`
    // once the generation has every verdict (see `settled`).
    super::settled::start_window(tx, &mut train, now)?;
    Ok(())
}

pub(super) fn store(
    tx: &Transaction<'_>,
    report: &Evidence,
    previous: usize,
    now: Timestamp,
) -> Result<()> {
    let pin = &report.pin;
    let current = report.passed.len() + report.failed.len();
    if current > previous {
        tx.execute(
            "INSERT INTO train_verdict_gains(train,generation,platform,at,gained)
             VALUES(?1,?2,?3,?4,?5)
             ON CONFLICT(train,generation,platform,at) DO UPDATE SET gained=gained+excluded.gained",
            params![
                sql_id(pin.train.0)?,
                sql_id(pin.generation)?,
                report.platform.as_str(),
                now.to_string(),
                (current - previous) as i64
            ],
        )?;
    }
    let required: Option<i64> = tx
        .query_row(
            "SELECT required FROM train_evidence_counts
             WHERE train=?1 AND generation=?2 AND platform=?3",
            params![
                sql_id(pin.train.0)?,
                sql_id(pin.generation)?,
                report.platform.as_str()
            ],
            |row| row.get(0),
        )
        .optional()?;
    let grew = required.is_none_or(|before| (before as usize) < report.required.len());
    let deferred = super::deferred::save(tx, report, grew)?;
    // Every field but the deferred keys, which have just been stored.
    let kept = Evidence {
        pin: report.pin.clone(),
        platform: report.platform,
        policy_hash: report.policy_hash.clone(),
        listing_complete: report.listing_complete,
        required: report.required.clone(),
        passed: report.passed.clone(),
        failed: report.failed.clone(),
        dropped_witnesses: report.dropped_witnesses.clone(),
        deferred: Vec::new(),
        incomplete: report.incomplete.clone(),
        failed_listings: report.failed_listings.clone(),
        listing_failures: report.listing_failures.clone(),
    };
    tx.execute(
        "INSERT INTO train_evidence(train,generation,platform,evidence_json) VALUES(?1,?2,?3,?4)
         ON CONFLICT(train,generation,platform) DO UPDATE SET evidence_json=excluded.evidence_json",
        params![
            sql_id(pin.train.0)?,
            sql_id(pin.generation)?,
            report.platform.as_str(),
            json(&kept)?
        ],
    )?;
    super::timeline::summarize(tx, &kept, deferred.as_deref())
}

/// What a relisting changed in one platform's obligations.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Relisted {
    pub removed: Vec<ResultKey>,
    pub added: usize,
}

/// The verifier listed the same head again and got different obligations: a check was switched
/// off, or a newly deployed Ignite lists a family differently, so a key disappeared or its input
/// hash changed. [`save_evidence`] keeps obligations only growing, so without this the platform
/// could never report again on this head and the train waited until it was escalated.
///
/// The new listing replaces the old obligations, but a relisting never erases a verdict: a key
/// that is still required keeps its pass or failure, and a failed key cannot be listed away, so
/// a failure still holds the train until a repair or deferral resolves it.
pub fn relist_evidence(
    tx: &Transaction<'_>,
    lease: &Lease,
    report: &Evidence,
    now: Timestamp,
) -> Result<Relisted> {
    let (mut train, operation) = authorize(tx, lease, now)?;
    if train.phase != Phase::Verifying
        || report.pin != train.pin
        || operation != Operation::Verify(report.platform)
    {
        return Err(reject(
            "the evidence is for a different verifier or train head",
        ));
    }
    let Some(old) = stored(tx, &report.pin, report.platform)? else {
        save_evidence(tx, lease, report, now)?;
        return Ok(Relisted {
            removed: vec![],
            added: report.required.len(),
        });
    };
    let relisted = replace(tx, &old, report, now)?;
    super::settled::start_window(tx, &mut train, now)?;
    Ok(relisted)
}

/// One platform's evidence for the pin, if it has reported.
pub(super) fn stored(conn: &Connection, pin: &Pin, platform: Os) -> Result<Option<Evidence>> {
    conn.query_row(
        "SELECT evidence_json FROM train_evidence
         WHERE train=?1 AND generation=?2 AND platform=?3",
        params![
            sql_id(pin.train.0)?,
            sql_id(pin.generation)?,
            platform.as_str()
        ],
        |row| row.get::<_, String>(0),
    )
    .optional()?
    .map(|text| decode(&text))
    .transpose()
}

/// Replace `old` with `report`, which may drop obligations but never a verdict: a key that is
/// still required keeps its pass or failure, and a failed key cannot be listed away.
pub(super) fn replace(
    tx: &Transaction<'_>,
    old: &Evidence,
    report: &Evidence,
    now: Timestamp,
) -> Result<Relisted> {
    let required: HashSet<_> = report.required.iter().collect();
    let passed: HashSet<_> = report.passed.iter().collect();
    let failed: HashSet<_> = report.failed.iter().collect();
    if !passed.is_subset(&required) || !failed.is_subset(&required) || !passed.is_disjoint(&failed)
    {
        return Err(reject("the train evidence has inconsistent verdicts"));
    }
    if old.pin != report.pin
        || old.platform != report.platform
        || old.policy_hash != report.policy_hash
    {
        return Err(reject("the report would replace earlier train evidence"));
    }
    if old.failed.iter().any(|k| !failed.contains(k)) {
        return Err(reject("a relisting cannot remove a failed train check"));
    }
    if old
        .passed
        .iter()
        .any(|k| required.contains(k) && !passed.contains(k))
    {
        return Err(reject("a relisting cannot erase a train verdict"));
    }
    let before: HashSet<_> = old.required.iter().collect();
    let relisted = Relisted {
        removed: old
            .required
            .iter()
            .filter(|k| !required.contains(k))
            .cloned()
            .collect(),
        added: report
            .required
            .iter()
            .filter(|k| !before.contains(k))
            .count(),
    };
    store(tx, report, old.passed.len() + old.failed.len(), now)?;
    Ok(relisted)
}

pub fn dispositions(conn: &Connection, id: TrainId) -> Result<Vec<Disposition>> {
    list(
        conn,
        "SELECT disposition_json FROM train_dispositions WHERE train=?1 ORDER BY source",
        [sql_id(id.0)?],
    )
}

/// A new cut need not include the original receipt. Keep consulting the last
/// decision about each source, even if several trains have passed since then.
pub fn exclusions(conn: &Connection) -> Result<Vec<Disposition>> {
    list(
        conn,
        "SELECT disposition_json FROM train_dispositions d WHERE d.excluded
         AND NOT EXISTS (SELECT 1 FROM train_dispositions newer
                         WHERE newer.source=d.source AND newer.train>d.train)
         ORDER BY d.train,d.source",
        [],
    )
}

/// The hub distinguishes a deferred landing from a repair being propagated.
/// Only a verified replacement can clear a previous exclusion.
pub fn save_disposition(
    tx: &Transaction<'_>,
    lease: &Lease,
    decision: &Disposition,
    exclude: bool,
    now: Timestamp,
) -> Result<()> {
    let (train, operation) = authorize(tx, lease, now)?;
    let (Operation::Exclude(source)
    | Operation::RevertTrain(source)
    | Operation::RevertStaging(source)
    | Operation::Propagate(source)
    | Operation::Repair(source)) = operation
    else {
        return Err(reject("the lease does not name a landing"));
    };
    if train.pin != decision.pin || source != decision.source {
        return Err(reject("the disposition is for another head or source"));
    }
    let previous = tx
        .query_row(
            "SELECT excluded,disposition_json FROM train_dispositions
             WHERE source=?1 ORDER BY train DESC LIMIT 1",
            [source.as_str()],
            |row| Ok((row.get::<_, bool>(0)?, row.get::<_, String>(1)?)),
        )
        .optional()?;
    let mut excluded = exclude;
    if let Some((carried, text)) = previous {
        let old: Disposition = decode(&text)?;
        if old.owner != decision.owner
            || (old.verified_replacement.is_some()
                && old.verified_replacement != decision.verified_replacement)
        {
            return Err(reject(
                "the disposition would replace its owner or verified repair",
            ));
        }
        if old.pin.train == train.pin.train
            && ((old.train != BranchDisposition::Pending
                && decision.train == BranchDisposition::Pending)
                || (old.staging != BranchDisposition::Pending
                    && decision.staging == BranchDisposition::Pending)
                || old
                    .evidence
                    .iter()
                    .any(|key| !decision.evidence.contains(key)))
        {
            return Err(reject(
                "the report would erase a branch decision or its evidence",
            ));
        }
        excluded |= carried;
    }
    tx.execute(
        "INSERT INTO train_dispositions(train,source,excluded,disposition_json) VALUES(?1,?2,?3,?4)
         ON CONFLICT(train,source) DO UPDATE SET excluded=excluded.excluded,
         disposition_json=excluded.disposition_json",
        params![
            sql_id(train.pin.train.0)?,
            source.as_str(),
            excluded && decision.verified_replacement.is_none(),
            json(decision)?
        ],
    )?;
    Ok(())
}
