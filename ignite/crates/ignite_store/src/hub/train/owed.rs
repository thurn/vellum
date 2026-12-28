//! What the next train owes when a train completes with a staging adaptation still open.
//!
//! The join of `staging` with the shipped `master` used to wait for every adaptation, and no
//! train is cut before the join. Trains 29 to 33 waited 11 to 226 minutes there in December 2026.
//! The hub now joins 20 minutes after the promotion and leaves the repair's disposition as it
//! is: `staging` still awaits the adaptation, so the row outlives the train and a restart.
//!
//! The next cut copies each such row into its record ([`at_cut`]), unless the adaptation landed
//! in time to be in the cut. While that train owes an adaptation:
//!
//! - The checks fixed by the earlier repair remain mandatory on every train that lacks it.
//! - A failure gets a repair on the pinned head. A staging receipt arriving before that work
//!   starts can supply the fix. Once assigned, the train repair proceeds independently.
//! - Only a real staging receipt settles the earlier disposition. Otherwise the next cut
//!   inherits it again, even when this train passes and ships.

use std::collections::{BTreeSet, HashSet};

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit, SessionId, TicketId, TreeId};
use ignite_core::protocol::emergency::EmergencyScope;
use ignite_core::protocol::hub::TrainRepairTarget;
use ignite_core::protocol::tickets::{LandedWork, Status, Ticket};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{
    ADAPTATION_KEY, ADAPTATION_WAIT_SECONDS, Append,
    BranchDisposition::{Adaptation, Applied},
    Disposition, Effect, Evidence, LandingGroup, Lease, Mutation, Operation, OwedAdaptation,
    OwedState, Phase, Record, Response,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};

use super::{authorize, groups, json, list, propagation, reject, restoration, save, sql_id};
use crate::Result;
use crate::hub::{emergency, tickets, tips};

/// The dispositions of completed trains whose repair `staging` still awaits.
fn left(conn: &Connection) -> Result<Vec<Disposition>> {
    list(
        conn,
        "SELECT d.disposition_json FROM train_dispositions d JOIN train_records r ON r.id=d.train
         WHERE json_type(d.disposition_json,'$.staging.adaptation')='text'
           AND json_extract(r.record_json,'$.phase')='complete' ORDER BY d.train,d.source",
        [],
    )
}

/// The `staging` landing that delivered the repair `d`, from the adaptation `ticket` itself or
/// from the landing it was closed for. `None` until the hub has accepted that landing.
pub(super) fn receipt(
    conn: &Connection,
    d: &Disposition,
    ticket: &Ticket,
) -> Result<Option<Commit>> {
    if ticket.status != Status::Closed {
        return Ok(None);
    }
    let receipt = if ticket.landed_at.is_some() {
        ticket
            .landed
            .as_ref()
            .and_then(|w| w.commits.last())
            .cloned()
    } else {
        super::adaptation::replacement(conn, d)?
    };
    match receipt {
        Some(sha) if restoration::accepted_at(conn, &sha)?.is_some() => Ok(Some(sha)),
        _ => Ok(None),
    }
}

fn delivered(conn: &Connection, d: &Disposition) -> Result<Option<Commit>> {
    let Adaptation(owner) = &d.staging else {
        return Ok(None);
    };
    match tickets::load(conn, owner.as_str())? {
        Some(ticket) => receipt(conn, d, &ticket),
        None => Ok(None),
    }
}

/// Whether the join may go ahead without `owner`: the ticket is open, and `record` was promoted
/// long enough ago. A ticket closed without a landing still holds the join until someone
/// nominates the landing that replaced it.
pub(super) fn carries(
    conn: &Connection,
    record: &Record,
    owner: &TicketId,
    now: Timestamp,
) -> Result<bool> {
    if record.phase != Phase::Reconciling
        || tickets::load(conn, owner.as_str())?.is_none_or(|t| t.status == Status::Closed)
    {
        return Ok(false);
    }
    Ok(promotion_time(conn, record)?
        .is_some_and(|at| now.seconds_since(at) >= ADAPTATION_WAIT_SECONDS))
}

/// An open staging adaptation holds reconciliation only until the next train can inherit it.
/// Before promotion the verifier can proceed independently. After recording a join the hub
/// only needs to confirm its push.
pub fn waiting_for_adaptation(conn: &Connection, record: &Record, now: Timestamp) -> Result<bool> {
    if record.phase != Phase::Reconciling
        || super::unfinished(conn, record.pin.train)?.is_some()
        || promotion_time(conn, record)?
            .is_none_or(|at| now.seconds_since(at) >= ADAPTATION_WAIT_SECONDS)
    {
        return Ok(false);
    }
    for decision in super::dispositions(conn, record.pin.train)? {
        if let Adaptation(owner) = decision.staging
            && tickets::load(conn, owner.as_str())?.is_some_and(|t| t.status != Status::Closed)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn promotion_time(conn: &Connection, record: &Record) -> Result<Option<Timestamp>> {
    let promoted: Option<String> = conn
        .query_row(
            "SELECT json_extract(effect_json,'$.finalized_at') FROM train_effects
             WHERE train=?1 AND operation=?2 ORDER BY generation DESC LIMIT 1",
            params![sql_id(record.pin.train.0)?, json(&Operation::Promote)?],
            |row| row.get(0),
        )
        .optional()?
        .flatten();
    promoted
        .map(|at| super::parse("train promotion", &at))
        .transpose()
}

/// What a train cut with `members` owes. An adaptation among them is already in the cut, so its
/// disposition is settled and nothing is owed.
pub(super) fn at_cut(
    tx: &Transaction<'_>,
    members: &[LandingGroup],
) -> Result<Vec<OwedAdaptation>> {
    let mut owed = Vec::new();
    for d in left(tx)? {
        if let Some(receipt) = delivered(tx, &d)?
            && members.iter().any(|g| g.receipt == receipt)
        {
            settle(tx, d, receipt)?;
            continue;
        }
        let Adaptation(ticket) = d.staging else {
            continue;
        };
        owed.push(OwedAdaptation {
            train: d.pin.train,
            source: d.source,
            ticket,
            checks: d.evidence,
            state: OwedState::Open,
        });
    }
    Ok(owed)
}

fn settle(tx: &Transaction<'_>, mut d: Disposition, receipt: Commit) -> Result<()> {
    d.staging = Applied(receipt);
    propagation::update(tx, &d)
}

fn disposition(conn: &Connection, owed: &OwedAdaptation) -> Result<Disposition> {
    super::dispositions(conn, owed.train)?
        .into_iter()
        .find(|d| d.source == owed.source)
        .ok_or_else(|| reject("the owed adaptation lost its repair"))
}

/// Records as carried each owed adaptation whose landing turns out to be in the train's cut,
/// such as one closed later for a landing that the cut already had. Returns whether any was.
pub(crate) fn refresh(tx: &Transaction<'_>, record: &Record) -> Result<bool> {
    if !record.owes() {
        return Ok(false);
    }
    let mut record = record.clone();
    let members = groups(tx, record.pin.train)?;
    let mut changed = false;
    for owed in record.owed.iter_mut().filter(|owed| owed.is_open()) {
        if let Some(receipt) = delivered(tx, &disposition(tx, owed)?)?
            && members.iter().any(|g| g.receipt == receipt)
        {
            owed.state = OwedState::Carried {
                receipt,
                head: record.pin.head.clone(),
            };
            changed = true;
        }
    }
    if changed {
        save(tx, &record)?;
    }
    Ok(changed)
}

/// An adaptation that landed on `staging` and is not on the train that owes it.
pub(crate) struct Landed {
    ticket: Ticket,
    receipt: Commit,
}

impl Landed {
    /// The hub names the operation as it names a repair of the landing `receipt`.
    pub(crate) fn operation(&self) -> Operation {
        Operation::Repair(self.receipt.clone())
    }

    /// The adaptation's landing in the form of a repair of `record`'s train.
    pub(crate) fn repair(
        &self,
        conn: &Connection,
        record: &Record,
        reference: &str,
    ) -> Result<Box<Append>> {
        let (_, work) = restoration::landed_work(conn, &self.receipt)?;
        let author = self.ticket.metadata.get(ADAPTATION_KEY);
        let session = self
            .ticket
            .session
            .clone()
            .or_else(|| SessionId::new(author?.get("author")?.as_str()?).ok());
        Ok(Box::new(Append {
            reference: reference.to_owned(),
            target: TrainRepairTarget {
                pin: record.pin.clone(),
                source: None,
                defer_at: record.defer_at.unwrap_or(record.escalate_at),
            },
            ticket: self.ticket.id.clone(),
            session: session.ok_or_else(|| reject("the adaptation names no session"))?,
            tree: match &self.ticket.tree {
                Some(tree) => tree.clone(),
                None => TreeId::new("tree-00").map_err(|e| reject(&e.to_string()))?,
            },
            work: LandedWork {
                bundle: Vec::new(),
                ..work
            },
            touched_families: None,
        }))
    }
}

/// The next adaptation to apply to `record`'s train. It moves the train's head, so an unfinished
/// write and an exclusion that is still to be made come first.
pub(crate) fn next(conn: &Connection, record: &Record) -> Result<Option<Landed>> {
    if !record.owes()
        || !matches!(record.phase, Phase::Verifying | Phase::Repairing)
        || super::unfinished(conn, record.pin.train)?.is_some()
        || !restoration::plan(conn, record.pin.train)?.verifiable()
    {
        return Ok(None);
    }
    // A late staging receipt must not move the head under a train repair or reapply its fix.
    let owners = super::repairs::owners(conn, record.pin.train)?;
    for owed in record.owed.iter().filter(|owed| owed.is_open()) {
        if owners.iter().any(|(_, repair)| {
            repair
                .evidence
                .iter()
                .any(|seen| seen.result.as_ref().is_some_and(|key| owed.covers(key)))
        }) {
            continue;
        }
        if let Some(receipt) = delivered(conn, &disposition(conn, owed)?)?
            && let Some(ticket) = tickets::load(conn, owed.ticket.as_str())?
        {
            return Ok(Some(Landed { ticket, receipt }));
        }
    }
    Ok(None)
}

fn authorized(
    tx: &Transaction<'_>,
    lease: &Lease,
    now: Timestamp,
) -> Result<(Record, Landed, Operation)> {
    let (record, operation) = authorize(tx, lease, now)?;
    let landed = next(tx, &record)?
        .filter(|landed| landed.operation() == operation)
        .ok_or_else(|| reject("the train owes no such adaptation"))?;
    Ok((record, landed, operation))
}

fn mark(record: &mut Record, ticket: &TicketId, state: OwedState) {
    if let Some(owed) = record
        .owed
        .iter_mut()
        .find(|owed| owed.is_open() && owed.ticket == *ticket)
    {
        owed.state = state;
    }
}

/// Records the push that applies an owed adaptation to the train. The response's lease and
/// effect are for that push, because leaving verification retires every earlier lease.
pub(crate) fn begin(
    tx: &Transaction<'_>,
    mutation: &Mutation,
    commits: &[Commit],
    now: Timestamp,
    response: &mut Response,
) -> Result<()> {
    let (mut record, landed, operation) = authorized(tx, &mutation.lease, now)?;
    let head = record.pin.head.clone();
    if mutation.operation != operation || mutation.expected_ref.as_ref() != Some(&head) {
        return Err(reject(
            "the adaptation was replayed onto another train head",
        ));
    }
    // An automatic freeze of landings waits for the train, as for a repair's copy to staging.
    if emergency::in_force(tx, now)?
        .is_some_and(|e| e.scope != EmergencyScope::Landings || e.until_master_holds.is_none())
    {
        return Err(reject("a manual stop prevents publication"));
    }
    if mutation.target == head {
        if !commits.is_empty() {
            return Err(reject("an empty replay has no commits"));
        }
        let receipt = landed.receipt;
        mark(
            &mut record,
            &landed.ticket.id,
            OwedState::Carried { receipt, head },
        );
        save(tx, &record)?;
        return super::release(tx, &mutation.lease, now);
    }
    if commits.last() != Some(&mutation.target) {
        return Err(reject("the replayed commits do not end at the target"));
    }
    let mut repair = landed.repair(tx, &record, &response.reference)?;
    repair.work.commits = commits.to_vec();
    if record.phase == Phase::Verifying {
        super::transition(tx, &mut record, Phase::Repairing, now)?;
    }
    let lease = super::claim(
        tx,
        &record.pin,
        &operation,
        &mutation.lease.writer,
        now,
        now.plus_seconds(tips::CLAIM_SECONDS),
    )?;
    let mutation = Mutation {
        lease: lease.clone(),
        ..mutation.clone()
    };
    let grant = super::journal::record_intent(tx, &mutation, Some(repair), &[], now)?;
    response.push_authorized = grant == super::Intent::New;
    response.effect = super::effect(tx, &mutation.id())?;
    response.lease = Some(lease);
    Ok(())
}

/// The adaptation's patch conflicts with the train's head. It is not tried again on this train:
/// upkeep files a repair ticket for the owed checks instead.
pub(crate) fn conflicted(
    tx: &Transaction<'_>,
    lease: &Lease,
    files: &[String],
    now: Timestamp,
) -> Result<()> {
    let (mut record, landed, _) = authorized(tx, lease, now)?;
    let state = OwedState::Conflicted {
        receipt: landed.receipt,
        head: record.pin.head.clone(),
        files: files.to_vec(),
    };
    mark(&mut record, &landed.ticket.id, state);
    save(tx, &record)?;
    super::release(tx, lease, now)
}

/// The train ref moved to `train.pin.head`, which applies `entry`. Returns whether that was an
/// owed adaptation. Its change came from `staging`, so nothing has to be copied back there.
pub(super) fn applied(tx: &Transaction<'_>, train: &mut Record, entry: &Effect) -> Result<bool> {
    let (Some(repair), Operation::Repair(receipt)) = (&entry.repair, &entry.intent.operation)
    else {
        return Ok(false);
    };
    let Some(owed) = train
        .owed
        .iter()
        .find(|owed| owed.is_open() && owed.ticket == repair.ticket)
    else {
        return Ok(false);
    };
    let head = train.pin.head.clone();
    let decision = Disposition {
        pin: train.pin.clone(),
        source: head.clone(),
        train: Applied(head.clone()),
        staging: Applied(receipt.clone()),
        owner: owed.ticket.clone(),
        evidence: owed.checks.clone(),
        verified_replacement: None,
    };
    tx.execute(
        "INSERT INTO train_dispositions(train,source,excluded,disposition_json)
         VALUES(?1,?2,0,?3)",
        params![sql_id(train.pin.train.0)?, head.as_str(), json(&decision)?],
    )?;
    let receipt = receipt.clone();
    mark(train, &repair.ticket, OwedState::Carried { receipt, head });
    Ok(true)
}

/// `master` moved to `train`, so the repairs it owed are there again.
pub(super) fn shipped(tx: &Transaction<'_>, train: &Record) -> Result<()> {
    for owed in &train.owed {
        if let Some(receipt) = owed.receipt() {
            settle(tx, disposition(tx, owed)?, receipt.clone())?;
        }
    }
    Ok(())
}

/// The checks of `platform` that the train must pass because an owed repair fixed them.
pub(crate) fn checks(record: &Record, platform: Os) -> impl Iterator<Item = &CheckName> {
    record
        .owed
        .iter()
        .flat_map(|owed| &owed.checks)
        .filter(move |key| key.platform.is_none_or(|os| os == platform))
        .map(|key| &key.check)
}

/// The owed checks that some verifier listed and deferred although nobody passed them. A check
/// that no complete listing names no longer exists at the head, and one in `switched_off` was
/// switched off by hand.
pub(crate) fn deferred(
    record: &Record,
    all: &[Evidence],
    switched_off: &[CheckName],
) -> Vec<CheckName> {
    let named: HashSet<_> = record
        .owed
        .iter()
        .flat_map(|owed| &owed.checks)
        .map(|key| (&key.check, key.platform))
        .collect();
    if named.is_empty() {
        return Vec::new();
    }
    let passed: HashSet<_> = all
        .iter()
        .flat_map(|e| &e.passed)
        .map(|key| (&key.check, key.platform))
        .collect();
    all.iter()
        .flat_map(|e| &e.deferred)
        .map(|key| (&key.check, key.platform))
        .filter(|key| named.contains(key) && !passed.contains(key))
        .map(|(check, _)| check.clone())
        .filter(|check| !switched_off.contains(check))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// The first adaptation that `staging` still lacks, with its repair. Trains cannot be turned off
/// before it lands: an ordinary promotion would ship `staging` without the repair.
pub(super) fn missing(conn: &Connection) -> Result<Option<(TicketId, Commit)>> {
    for d in left(conn)? {
        if delivered(conn, &d)?.is_none()
            && let Adaptation(ticket) = d.staging
        {
            return Ok(Some((ticket, d.source)));
        }
    }
    Ok(None)
}
