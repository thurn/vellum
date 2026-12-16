//! When a generation's failures may be repaired.
//!
//! Train 3's first generation went to repairing at 7:37 AM on December 16, 35 minutes after its
//! first Rust failure, with 4,183 of its 4,191 `rust` checks still without a verdict. Upkeep had
//! filed a repair ticket for the one failure in the verifier's partial evidence, and the repair's
//! append moved the train to repairing, which ended the verification. Two more Rust failures
//! then surfaced one generation at a time, and each cost a repair and a full re-verification.
//!
//! With `[train] repair_after_verdicts`, a generation is repaired only once it is settled: every
//! canonical verifier has a complete listing and a verdict for every obligation. Until then
//! upkeep files no repair ticket for a failed check, the hub accepts no repair append and no
//! attribution report, and the repair window does not start, so the one repair ticket filed for
//! the generation lists every failure. A failed build check settles the generation at once: no
//! other check can run until the build is repaired, and the broken-build revert starts then.

use std::collections::HashSet;

use ignite_core::tipround::shared::train::{Evidence, Record};
use rusqlite::{Connection, Transaction};

use super::evidence;
use crate::Result;
use crate::hub::candidate_round;

/// Whether every obligation of `evidence` has a verdict and its listing is complete.
#[must_use]
pub fn complete(evidence: &Evidence) -> bool {
    if !evidence.listing_complete {
        return false;
    }
    let verdicts: HashSet<_> = evidence.passed.iter().chain(&evidence.failed).collect();
    evidence.required.iter().all(|key| verdicts.contains(key))
}

/// Whether the published policy holds a generation's repairs until it is settled.
fn waits(conn: &Connection) -> Result<bool> {
    Ok(candidate_round::policy(conn)?
        .and_then(|policy| policy.train)
        .is_some_and(|settings| settings.repair_after_verdicts))
}

/// Whether the generation at `record.pin` is settled: a build check failed, or every canonical
/// verifier of the published roster reported complete evidence.
pub fn settled(conn: &Connection, record: &Record) -> Result<bool> {
    if record.broken_build.is_some() {
        return Ok(true);
    }
    let Some(policy) = candidate_round::policy(conn)? else {
        return Ok(false);
    };
    let reports = evidence(conn, &record.pin)?;
    Ok(policy.train_verifiers().keys().all(|platform| {
        reports
            .iter()
            .any(|report| report.platform == *platform && complete(report))
    }))
}

/// Whether the failures of the generation at `record.pin` may be repaired now: the policy does
/// not hold repairs for verdicts, or the generation is settled.
pub fn repairable(conn: &Connection, record: &Record) -> Result<bool> {
    Ok(!waits(conn)? || settled(conn, record)?)
}

/// Starts the repair window of `record` once the generation has a failure and may be repaired.
/// The window is the policy's `defer_after_minutes` from now, and a window already started is
/// kept.
pub(super) fn start_window(
    tx: &Transaction<'_>,
    record: &mut Record,
    now: ignite_core::time::Timestamp,
) -> Result<()> {
    if record.first_failure_at.is_some()
        || !evidence(tx, &record.pin)?
            .iter()
            .any(|report| !report.failed.is_empty())
        || !repairable(tx, record)?
    {
        return Ok(());
    }
    let minutes = candidate_round::policy(tx)?
        .and_then(|policy| policy.train)
        .map_or_else(
            || ignite_core::config::Train::default().defer_after_minutes,
            |settings| settings.defer_after_minutes,
        );
    super::start_repair_window(tx, record, minutes, now)
}
