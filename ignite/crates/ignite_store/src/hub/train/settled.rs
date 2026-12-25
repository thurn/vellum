//! When a generation's failures may be repaired.
//!
//! Train 3's first generation went to repairing at 7:37 AM on December 16, 35 minutes after its
//! first Rust failure, with 4,183 of its 4,191 `rust` checks still without a verdict. Upkeep had
//! filed a repair ticket for the one failure in the verifier's partial evidence, and the repair's
//! append moved the train to repairing, which ended the verification. Two more Rust failures
//! then surfaced one generation at a time, and each cost a repair and a full re-verification.
//!
//! With `[train] repair_after_verdicts`, a generation is repaired only once it is settled: every
//! canonical verifier has a complete listing and a verdict for every obligation. Until then the
//! hub accepts no repair append and no attribution report, and the repair window does not start,
//! so the one repair that lands for the generation fixes every failure. A failed build check
//! settles the generation at once: no other check can run until the build is repaired, and the
//! broken-build revert starts then.
//!
//! Upkeep still files the repair ticket at the generation's first failure and adds each later
//! failure to it, so its worker starts while verification continues. On release train 7
//! (December 17) a check failed at 3:09 PM, but the repair ticket was filed only at the train's
//! 3:58 PM deadline, and the repair then took until 5:26 PM. Only the landing waits for the
//! verdicts (see [`hold`]).
//!
//! A check whose run the verifier gave up on (`Evidence::incomplete`) counts as answered here,
//! though never for promotion. On December 16 the train's own copy of an oracle harness did not
//! compile, so 12,527 checks stayed without a verdict in every generation of release train 3.
//! Tickets for those incomplete checks were filed against the train head, but their workers
//! found the cause already fixed on staging and closed them, and the train waited six hours for
//! its escalation. With repairs held for every verdict, such a generation would never settle:
//! no repair ticket would be filed and no repair could be appended. Counting the given-up
//! checks lets the generation settle, so its repair ticket names them (see
//! `upkeep::train_repairs`) and the train's own copy can be fixed.

use std::collections::HashSet;

use ignite_core::ids::TicketId;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{Evidence, Phase, Pin, Record};
use rusqlite::{Connection, Transaction};

use super::{evidence, failures};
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

/// Whether every obligation of `evidence` has a verdict or was given up on, and either its
/// listing is complete or every missing listing failed on this verifier (`failed_listings`).
/// A generation in which every verifier's evidence is answered gets no more verdicts without a
/// repair.
#[must_use]
pub fn answered(evidence: &Evidence) -> bool {
    if !evidence.listing_complete && evidence.failed_listings.is_empty() {
        return false;
    }
    let answers: HashSet<_> = evidence
        .passed
        .iter()
        .chain(&evidence.failed)
        .chain(&evidence.incomplete)
        .collect();
    evidence.required.iter().all(|key| answers.contains(key))
}

/// The published policy holds a generation's repairs until it is settled, or until the train's
/// deadline when it has one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hold {
    pub deadline: Option<Timestamp>,
}

/// How the published policy holds the repairs of `record`'s train, or `None` when it accepts a
/// repair at the first failure.
pub fn hold(conn: &Connection, record: &Record) -> Result<Option<Hold>> {
    Ok(candidate_round::policy(conn)?
        .and_then(|policy| policy.train)
        .filter(|settings| settings.repair_after_verdicts)
        .map(|settings| Hold {
            deadline: settings.deadline(record),
        }))
}

/// Whether the published policy holds a generation's repairs until it is settled.
fn waits(conn: &Connection) -> Result<bool> {
    Ok(candidate_round::policy(conn)?
        .and_then(|policy| policy.train)
        .is_some_and(|settings| settings.repair_after_verdicts))
}

/// Whether the generation at `record.pin` is settled: a build check failed, or every canonical
/// verifier of the published roster reported answered evidence (see [`answered`]).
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
            .any(|report| report.platform == *platform && answered(report))
    }))
}

/// Whether the failures of the generation at `record.pin` may be repaired at `now`: the policy
/// does not hold repairs for verdicts, the generation is settled, or the train is past its
/// deadline. Past the deadline the train ships what it has proved, so its first failure starts
/// the repair (see `deadline`): on train 5 a generation failed two checks at 8:13 AM with
/// 149,951 checks still to run, and waiting for them would have held the repair until noon.
pub fn repairable(conn: &Connection, record: &Record, now: Timestamp) -> Result<bool> {
    Ok(!waits(conn)? || super::deadline::past(conn, record, now)? || settled(conn, record)?)
}

/// Where the generation that a repair ticket repairs stands, for a worker who saved the repair
/// with `ignite release --hold-until train` (see the hub's `upkeep::freeze_holds`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Awaiting {
    /// The generation the train is at now.
    pub pin: Pin,
    /// Whether the hub accepts a repair of that generation at `now` (see [`repairable`]).
    /// While the train is repairing, another owner's repair already ended the verification,
    /// so the hub accepts this one too.
    pub repairable: bool,
    /// The train's deadline, after which its first failure may be repaired.
    pub deadline: Option<Timestamp>,
}

/// Where the generation that `ticket` repairs stands at `now`, or `None` when the ticket owns
/// no repair of a train that is verifying or repairing: the train finished, was rolled back,
/// or the ticket never owned a repair.
pub fn awaiting(conn: &Connection, ticket: &TicketId, now: Timestamp) -> Result<Option<Awaiting>> {
    let Some((record, _)) = super::repairs::owned(conn, ticket)? else {
        return Ok(None);
    };
    if !matches!(record.phase, Phase::Verifying | Phase::Repairing)
        || super::status(conn)?.rollback.is_some()
    {
        return Ok(None);
    }
    let repairable = record.phase == Phase::Repairing || repairable(conn, &record, now)?;
    let deadline = candidate_round::policy(conn)?
        .and_then(|policy| policy.train)
        .and_then(|settings| settings.deadline(&record));
    Ok(Some(Awaiting {
        pin: record.pin,
        repairable,
        deadline,
    }))
}

/// Starts the repair window of `record` once the generation has a failure and may be repaired.
/// The window is the policy's `defer_after_minutes` from now, and a window already started is
/// kept.
pub(super) fn start_window(
    tx: &Transaction<'_>,
    record: &mut Record,
    now: Timestamp,
) -> Result<()> {
    if record.first_failure_at.is_some()
        || !failures(tx, &record.pin)?
            .iter()
            .any(|report| !report.failed.is_empty())
        || !repairable(tx, record, now)?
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
