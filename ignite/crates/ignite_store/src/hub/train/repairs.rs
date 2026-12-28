//! Ownership of a release failure outlives a verifier attempt and a ticket claim.

use std::collections::BTreeMap;

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit, MachineId, TicketId};
use ignite_core::protocol::hub::{RegressionReport, ResultKey, TrainRepairTarget};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{
    Append, BranchDisposition, Disposition, LandingGroup, Mutation, Operation, Phase, Pin, Record,
    Response, TrainId,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};

use super::{decode, json, reject, sql_id};
use crate::hub::{batch, emergency, tickets, tips};
use crate::{Result, StoreError};

pub use ignite_core::protocol::tickets::TRAIN_REPAIR_LABEL as LABEL;
pub const INFRASTRUCTURE_LABEL: &str = "train-infrastructure";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    Landing(Commit),
    Unattributed,
    Infrastructure(Os),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sighting {
    pub pin: Pin,
    pub platform: Os,
    pub result: Option<ResultKey>,
    pub attribution: Option<RegressionReport>,
    pub infrastructure: Option<String>,
    /// The verifier gave up on `result` without a verdict (`Evidence::incomplete`), rather than
    /// seeing it fail.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_verdict: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listing_output: Option<String>,
}

impl Sighting {
    /// The landing that a verifier confirmed to have caused this failure.
    #[must_use]
    pub fn culprit(&self) -> Option<&Commit> {
        self.attribution
            .as_ref()
            .filter(|report| report.caused_by.is_some())
            .map(|report| &report.first_bad)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Repair {
    /// With `[train] repair_after_verdicts` one ticket holds all of a generation's failures, so
    /// it stays `Unattributed` and each sighting names its own culprit (see
    /// [`Sighting::culprit`]).
    pub cause: Cause,
    pub landing: Option<LandingGroup>,
    pub original_authors: BTreeMap<TicketId, String>,
    pub evidence: Vec<Sighting>,
    /// When the train shipped without this repair and upkeep made the ticket an ordinary
    /// `staging` ticket. The train no longer decides what happens to the ticket after that.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub staging_since: Option<Timestamp>,
}

impl Repair {
    /// Whether a failure on this ticket was traced to the landing `receipt`.
    #[must_use]
    pub fn blames(&self, receipt: &Commit) -> bool {
        self.evidence
            .iter()
            .any(|seen| seen.culprit() == Some(receipt))
    }
}

pub fn owners(conn: &Connection, train: TrainId) -> Result<Vec<(TicketId, Repair)>> {
    let mut query = conn.prepare_cached(
        "SELECT ticket, repair_json FROM train_repairs WHERE train=?1 ORDER BY ticket",
    )?;
    query
        .query_map([sql_id(train.0)?], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .map(|row| {
            let (ticket, repair) = row?;
            Ok((super::parse("repair ticket", &ticket)?, decode(&repair)?))
        })
        .collect()
}

fn cause_key(cause: &Cause, ticket: &TicketId) -> Result<String> {
    match cause {
        // A train can hold up to two provisional owners at once, so key each one by its ticket
        // while keeping one row per attributed landing or infrastructure platform.
        Cause::Unattributed => Ok(format!("unattributed:{ticket}")),
        Cause::Landing(_) | Cause::Infrastructure(_) => json(cause),
    }
}

pub fn save(
    tx: &Transaction<'_>,
    train: TrainId,
    ticket: &TicketId,
    repair: &Repair,
) -> Result<()> {
    tx.execute(
        "INSERT INTO train_repairs(train,cause,ticket,repair_json) VALUES (?1,?2,?3,?4)
         ON CONFLICT(ticket) DO UPDATE SET cause=excluded.cause,repair_json=excluded.repair_json",
        params![
            sql_id(train.0)?,
            cause_key(&repair.cause, ticket)?,
            ticket.as_str(),
            json(repair)?
        ],
    )?;
    Ok(())
}

/// An open repair ticket of a train that accepts no more repairs.
pub struct Sealed {
    pub train: Record,
    pub ticket: TicketId,
    pub repair: Repair,
}

/// The open repair tickets of trains that accept no more repairs, except those already handed
/// to `staging`.
pub fn sealed(conn: &Connection) -> Result<Vec<Sealed>> {
    let mut query = conn.prepare_cached(
        "SELECT tr.record_json, r.ticket, r.repair_json FROM train_repairs r
         JOIN train_records tr ON tr.id=r.train
         JOIN tickets t ON t.id=r.ticket
         WHERE t.status<>'closed'
           AND json_extract(r.repair_json,'$.staging_since') IS NULL
           AND json_extract(tr.record_json,'$.phase') IN ('promoting','reconciling','complete')",
    )?;
    query
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?
        .map(|row| {
            let (train, ticket, repair) = row?;
            Ok(Sealed {
                train: decode(&train)?,
                ticket: super::parse("repair ticket", &ticket)?,
                repair: decode(&repair)?,
            })
        })
        .collect()
}

pub(crate) fn owned(conn: &Connection, ticket: &TicketId) -> Result<Option<(Record, Repair)>> {
    conn.query_row(
        "SELECT t.record_json,r.repair_json FROM train_repairs r JOIN train_records t ON t.id=r.train
         WHERE r.ticket=?1",
        [ticket.as_str()],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
    )
    .optional()?
    .map(|(train, repair)| Ok((decode(&train)?, decode(&repair)?)))
    .transpose()
}

pub use ignite_core::protocol::tickets::RepairTarget as Target;

pub fn target(conn: &Connection, ticket: &TicketId) -> Result<Target> {
    let Some((train, repair)) = owned(conn, ticket)? else {
        return Ok(Target::Ordinary);
    };
    if repair.staging_since.is_some() {
        return Ok(Target::Ordinary);
    }
    if repair.evidence.is_empty()
        || !matches!(train.phase, Phase::Verifying | Phase::Repairing)
        || super::status(conn)?.rollback.is_some()
    {
        return Ok(Target::Inactive);
    }
    let source = match repair.cause {
        Cause::Landing(commit) => super::failures(conn, &train.pin)?
            .iter()
            .any(|snapshot| {
                repair.evidence.iter().any(|seen| {
                    seen.attribution
                        .as_ref()
                        .is_some_and(|report| report.caused_by.is_some())
                        && seen
                            .result
                            .as_ref()
                            .is_some_and(|key| snapshot.failed.contains(key))
                })
            })
            .then_some(commit),
        Cause::Unattributed => None,
        Cause::Infrastructure(_) => return Ok(Target::Ordinary),
    };
    let defer_at = match train.defer_at {
        Some(at) => at,
        None => expected_window_end(conn, &train)?,
    };
    Ok(Target::Active(TrainRepairTarget {
        pin: train.pin,
        source,
        defer_at,
    }))
}

/// When the repair window of `train`, which has not started, is expected to end: the train's
/// deadline, or with no deadline, `defer_after_minutes` after the cut.
///
/// Upkeep files a repair at the generation's first failure, but with `repair_after_verdicts` the
/// window starts only once the generation has every verdict (see `settled::start_window`). On
/// December 17 `target` refused such a repair as having no deadline, and the error failed every
/// machine's request for work for 42 minutes.
fn expected_window_end(conn: &Connection, train: &Record) -> Result<Timestamp> {
    let settings = crate::hub::candidate_round::policy(conn)?.and_then(|policy| policy.train);
    if let Some(deadline) = settings.as_ref().and_then(|s| s.deadline(train)) {
        return Ok(deadline);
    }
    let minutes = settings.map_or_else(
        || ignite_core::config::Train::default().defer_after_minutes,
        |s| s.defer_after_minutes,
    );
    Ok(train.started_at.plus_seconds(f64::from(minutes) * 60.0))
}

/// A repair has no staging receipt. Keep its displaced checks on every
/// subsequent verification of this train, including after writer recovery.
pub(crate) fn displaced(
    conn: &Connection,
    train: TrainId,
) -> Result<Vec<ignite_core::ids::CheckName>> {
    super::list(
        conn,
        "SELECT DISTINCT json_quote(c.value)
         FROM train_effects e, json_each(e.effect_json, '$.repair.work.displaced_catches') c
         WHERE e.train=?1 AND json_extract(e.effect_json, '$.finalized_at') IS NOT NULL",
        [sql_id(train.0)?],
    )
}

/// A worker can request just one write for its own checkout. Only canonical
/// verifiers can claim arbitrary operations or recover another writer's lease.
pub(crate) fn append(
    tx: &Transaction<'_>,
    machine: &MachineId,
    request: &Append,
    response: &mut Response,
    now: Timestamp,
) -> Result<()> {
    use ignite_core::protocol::tickets::Status;

    let ticket = tickets::load(tx, request.ticket.as_str())?
        .ok_or_else(|| reject("unknown repair ticket"))?;
    if ticket.status != Status::InProgress
        || ticket.machine.as_ref() != Some(machine)
        || ticket.session.as_ref() != Some(&request.session)
        || ticket.tree.as_ref() != Some(&request.tree)
        || request.reference != response.reference
        || !request.work.bundle.is_empty()
        || request.work.emergency_heard.is_none()
        || emergency::in_force(tx, now)?
            .is_some_and(|e| e.refuses_landing(Some(&request.session), Some(&ticket.id)))
    {
        return Err(reject("the repair is not authorized for this checkout"));
    }
    let Target::Active(current) = target(tx, &ticket.id)? else {
        return Err(reject("the repair no longer has a train"));
    };
    if current != request.target {
        return Err(reject("the train repair target changed"));
    }
    let pin = &current.pin;
    let head = request
        .work
        .commits
        .last()
        .ok_or_else(|| reject("empty repair"))?;
    let operation = Operation::Repair(current.source.unwrap_or_else(|| head.clone()));
    let mut record = super::current(tx, pin)?;
    // Past the deadline, a repair that reruns most of the generation costs more than the train
    // has left (see `deadline`).
    let fixes = fixed_checks(tx, &ticket.id, pin)?;
    super::deadline::refuse_wide_repair(tx, &record, request, &fixes, now)?;
    // An exclusion may block repairs. A new repair can resolve a verifier's conflict.
    if record.blocked.is_some() && record.blocked.as_deref() != super::verification_reason(&record)
    {
        return Err(reject("the release train is blocked"));
    }
    // Two owners can be repairing the same cut. The first append starts
    // verification again. Invalidate those attempts before the next append.
    if record.phase == Phase::Verifying {
        // A repair ends the generation's verification, so it waits for every verdict (see
        // `settled`).
        if !super::settled::repairable(tx, &record, now)? {
            return Err(reject(
                "the train generation is still verifying and accepts the repair only once every \
                 check has a verdict. Run `ignite release --hold-until train -m \"<what the fix \
                 does>\"` to save the work: the ticket is offered again as soon as the generation \
                 accepts the repair, moves on, or reaches the train's deadline",
            ));
        }
        if super::unfinished(tx, pin.train)?.is_some() {
            return Err(reject("an earlier write needs observation"));
        }
        if !super::restoration::plan(tx, pin.train)?.verifiable() {
            return Err(reject(
                "resolve the train exclusions before appending a repair",
            ));
        }
        super::transition(tx, &mut record, Phase::Repairing, now)?;
    }
    let lease = super::claim(
        tx,
        pin,
        &operation,
        machine,
        now,
        now.plus_seconds(tips::CLAIM_SECONDS),
    )?;
    let mutation = Mutation {
        lease: lease.clone(),
        operation,
        expected_ref: Some(pin.head.clone()),
        target: head.clone(),
    };
    let grant =
        super::journal::record_intent(tx, &mutation, Some(Box::new(request.clone())), &[], now)?;
    response.push_authorized = grant == super::Intent::New;
    response.effect = super::effect(tx, &mutation.id())?;
    response.lease = Some(lease);
    Ok(())
}

/// The checks `ticket`'s repair fixes at `pin`.
fn fixed_checks(conn: &Connection, ticket: &TicketId, pin: &Pin) -> Result<Vec<CheckName>> {
    Ok(owned(conn, ticket)?
        .into_iter()
        .flat_map(|(_, repair)| repair.evidence)
        .filter(|seen| seen.pin == *pin)
        .filter_map(|seen| seen.result.map(|key| key.check))
        .collect())
}

/// Records the checks of `request` for upkeep when `refused`, the error the hub is about to
/// answer it with, is the refusal of a repair too wide for a train past its deadline.
pub(crate) fn keep_refusal(
    conn: &Connection,
    request: &Append,
    refused: &StoreError,
    now: Timestamp,
) -> Result<()> {
    let pin = &request.target.pin;
    let StoreError::Rejected(reason) = refused else {
        return Ok(());
    };
    let Some(record) = super::status(conn)?.active.filter(|r| r.pin == *pin) else {
        return Ok(());
    };
    let fixes = fixed_checks(conn, &request.ticket, pin)?;
    let wide = super::deadline::wide_refusal(conn, &record, request, &fixes, now)?;
    if wide.as_ref() == Some(reason) {
        super::deadline::keep_refused(conn, pin, &request.ticket, &fixes, now)?;
    }
    Ok(())
}

/// Each confirmed fix has its own staging obligation, even if two attempts
/// repaired the same original receipt. The effect retains the original range.
pub(super) fn enqueue(tx: &Transaction<'_>, pin: &Pin, request: &Append) -> Result<()> {
    // A later attempt can reuse the ticket. Snapshot the failures this
    // repair addressed before the owner changes on another generation.
    let evidence: Vec<_> = owned(tx, &request.ticket)?
        .into_iter()
        .flat_map(|(_, repair)| repair.evidence)
        .filter(|s| s.pin == request.target.pin)
        // A check the verifier gave up on was never seen failing, so staging owes no pass for it.
        .filter(|s| !s.no_verdict)
        .filter_map(|s| s.result)
        .collect();
    // A repair solely for inherited checks already has an integration owner. A mixed
    // repair must still propagate so the unrelated changes reach the integration branch.
    let record = super::current(tx, &request.target.pin)?;
    let staging = if !evidence.is_empty()
        && evidence.iter().all(|key| {
            record
                .owed
                .iter()
                .any(|owed| owed.is_open() && owed.covers(key))
        }) {
        BranchDisposition::IntentionalDifference(
            "The train repaired inherited checks directly. The original staging adaptation remains responsible for integration.".into(),
        )
    } else {
        BranchDisposition::Pending
    };
    let decision = Disposition {
        pin: pin.clone(),
        source: pin.head.clone(),
        train: BranchDisposition::Applied(pin.head.clone()),
        staging,
        owner: request.ticket.clone(),
        evidence,
        verified_replacement: None,
    };
    tx.execute(
        "INSERT INTO train_dispositions(train,source,excluded,disposition_json)
         VALUES(?1,?2,0,?3) ON CONFLICT(train,source) DO NOTHING",
        params![sql_id(pin.train.0)?, pin.head.as_str(), json(&decision)?],
    )?;
    Ok(())
}

/// Closing the owner must not create an integration receipt. If verification
/// fails again, upkeep can reopen this owner with its original deadline.
pub(crate) fn finish(
    tx: &mut Transaction<'_>,
    request: &Append,
    machine: &MachineId,
    now: Timestamp,
) -> Result<()> {
    use ignite_core::protocol::tickets::{BatchRequest, Operation, Status};
    let id = request.ticket.as_str();
    if tickets::load(tx, id)?.is_none_or(|ticket| ticket.status == Status::Closed) {
        return Ok(());
    }
    let head = request
        .work
        .commits
        .last()
        .expect("a recorded repair has commits");
    let batch = BatchRequest {
        preconditions: vec![],
        ops: vec![Operation::Close {
            id: id.to_owned(),
            reason: format!(
                "Repaired release train {} at {head}. {}",
                request.target.pin.train.0, request.work.note
            ),
            include_ready: false,
        }],
    };
    crate::hub::fleet::release_reservation(tx, id)?;
    match batch::apply_automatic_in(tx, &batch, request.session.as_str(), machine.as_str(), now)? {
        batch::BatchOutcome::Applied(_) => Ok(()),
        batch::BatchOutcome::Conflict(_) => Err(reject("the repair owner changed")),
    }
}
