//! A shipped head can contain repairs and release-only reversions. The
//! journal identifies each patch even when several commits form one repair.

use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::emergency::EmergencyScope;
use ignite_core::protocol::tickets::{BatchRequest, Operation as Edit, TicketFields, TicketType};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::{
    Policy,
    train::{
        self,
        BranchDisposition::{
            Adaptation, Applied, Equivalent, IntentionalDifference, Removed, Retained,
        },
        Effect, Lease, Mutation, Operation, Phase, Record, Response, TrainId,
    },
};
use rusqlite::{Connection, Transaction};

use super::{authorize, dispositions, evidence, list, propagation, reject, sql_id};
use crate::Result;
use crate::hub::{batch, emergency, tickets};

/// A train is sealed by evidence from the hosts it waits for
/// (`Policy::train_verifiers`), not from every canonical host: a platform that no
/// train family needs never posts evidence, so requiring it refused every
/// promotion of a train that had otherwise finished.
pub(crate) fn require_seal(conn: &Connection, record: &Record, policy: &Policy) -> Result<()> {
    if record.phase != Phase::Promoting
        || !train::sealed(
            &record.pin,
            &super::policy_hash::current(conn, policy)?,
            policy.train_verifiers().into_keys(),
            &evidence(conn, &record.pin)?,
        )
    {
        return Err(reject(
            "promotion requires complete exact evidence for the current train",
        ));
    }
    Ok(())
}

/// Whether `owner` is the ticket that upkeep filed to adapt the repair `source` of `train`.
fn names(conn: &Connection, owner: &TicketId, source: &Commit, train: TrainId) -> Result<bool> {
    Ok(tickets::load(conn, owner.as_str())?.is_some_and(|t| {
        t.metadata
            .get(train::ADAPTATION_KEY)
            .is_some_and(|data| data["source"] == source.as_str() && data["train"] == train.0)
    }))
}

pub(crate) fn changes(conn: &Connection, record: &Record) -> Result<Vec<Commit>> {
    let id = record.pin.train;
    let entries: Vec<Effect> = list(
        conn,
        "SELECT effect_json FROM train_effects WHERE train=?1
         AND json_extract(effect_json,'$.finalized_at') IS NOT NULL
         AND (json_type(operation,'$.repair') IS NOT NULL
           OR json_type(operation,'$.revert_train') IS NOT NULL
           OR json_type(operation,'$.exclude') IS NOT NULL) ORDER BY generation",
        [sql_id(id.0)?],
    )?;
    let decisions = dispositions(conn, id)?;
    let mut commits = Vec::new();
    let mut previous = &record.cut;
    for entry in &entries {
        let m = &entry.intent;
        let pin = &m.lease.pin;
        let target = &m.target;
        if pin.train != id
            || pin.generation >= record.pin.generation
            || &pin.head != previous
            || m.expected_ref.as_ref() != Some(previous)
            || entry.observed.as_ref().and_then(|o| o.remote.as_ref()) != Some(target)
        {
            return Err(reject(
                "the train journal does not connect the cut to the head",
            ));
        }
        match &m.operation {
            Operation::Repair(_) => {
                let repair = entry
                    .repair
                    .as_ref()
                    .ok_or_else(|| reject("missing repair range"))?;
                let d = decisions
                    .iter()
                    .find(|d| {
                        &d.source == target
                            && d.owner == repair.ticket
                            && d.train == Applied(target.clone())
                            && d.pin.head == *target
                            && d.pin.generation == pin.generation + 1
                    })
                    .ok_or_else(|| reject("missing repair disposition"))?;
                let accounted = match &d.staging {
                    Applied(_) => true,
                    Equivalent(_) => !d.evidence.is_empty(),
                    IntentionalDifference(reason) => !reason.trim().is_empty(),
                    Adaptation(owner)
                        if record.phase == Phase::Promoting
                            || super::unfinished(conn, id)?.is_some()
                            || super::owed::carries(conn, record, owner)? =>
                    {
                        names(conn, owner, target, id)?
                    }
                    _ => false,
                };
                if !accounted
                    || repair.target.pin != *pin
                    || repair.work.commits.last() != Some(target)
                {
                    return Err(reject("the repair has no confirmed staging disposition"));
                }
                commits.extend_from_slice(&repair.work.commits);
            }
            Operation::RevertTrain(source) | Operation::Exclude(source) => {
                if entry.removed_groups.first() != Some(source)
                    || entry.removed_groups.iter().any(|receipt| {
                        !decisions.iter().any(|d| {
                            d.source == *receipt
                                && d.pin == *pin
                                && d.train == Removed(target.clone())
                                && matches!(d.staging, Retained | Removed(_))
                        })
                    })
                {
                    return Err(reject("a deferred group needs a staging decision"));
                }
                commits.push(target.clone());
            }
            _ => return Err(reject("unexpected train change")),
        }
        previous = target;
    }
    // A train-only range cannot include a later staging receipt, even
    // if it was mistakenly reported as part of a repair.
    if !commits.is_empty()
        && conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM json_each(?1) c JOIN candidate_receipts r
         ON c.value=r.commit_sha WHERE r.accepted_at IS NOT NULL)",
            [super::json(&commits)?],
            |row| row.get::<_, bool>(0),
        )?
    {
        return Err(reject("the train contains an unselected staging receipt"));
    }
    if *previous != record.pin.head {
        return Err(reject("the train head has unaccounted changes"));
    }
    Ok(commits)
}

/// A staging adaptation can land after shipment. Closing its ticket alone
/// does not establish delivery. Require its receipt in the integration range. An adaptation
/// that is still open does not hold the join, and its disposition stays unsettled for the next
/// train (see `owed`).
pub(crate) fn adaptations_ready(
    tx: &Transaction<'_>,
    record: &Record,
    history: &[Commit],
    now: Timestamp,
) -> Result<bool> {
    // The join is recorded and only its push is to be confirmed. An adaptation that landed
    // after that join may be too late for the next cut, so its disposition is left alone.
    if record.phase == Phase::Reconciling && super::unfinished(tx, record.pin.train)?.is_some() {
        return Ok(true);
    }
    for mut d in dispositions(tx, record.pin.train)? {
        let Adaptation(owner) = &d.staging else {
            continue;
        };
        if super::owed::carries(tx, record, owner)? {
            continue;
        }
        let receipt = match tickets::load(tx, owner.as_str())? {
            Some(ticket) => super::owed::receipt(tx, &d, &ticket)?,
            None => None,
        };
        let Some(receipt) = receipt.filter(|sha| history.contains(sha)) else {
            if record.phase == Phase::Reconciling {
                super::join_steps::held(tx, record, now)?;
            }
            return Ok(false);
        };
        d.staging = Applied(receipt);
        propagation::update(tx, &d)?;
    }
    Ok(true)
}

pub(crate) fn begin(
    tx: &Transaction<'_>,
    record: &Record,
    mutation: &Mutation,
    now: Timestamp,
    response: &mut Response,
) -> Result<()> {
    if emergency::in_force(tx, now)?
        .is_some_and(|e| e.scope != EmergencyScope::Landings || e.until_master_holds.is_none())
    {
        return Err(reject("a manual stop prevents publication"));
    }
    changes(tx, record)?;
    if mutation.operation == Operation::Reconcile {
        return propagation::staging_intent(tx, mutation, &[], now, response);
    }
    let policy =
        crate::hub::candidate_round::policy(tx)?.ok_or_else(|| reject("missing train policy"))?;
    require_seal(tx, record, &policy)?;
    response.push_authorized = super::intent(tx, mutation, now)? == super::Intent::New;
    response.effect = super::effect(tx, &mutation.id())?;
    Ok(())
}

/// A change of first parent fences the previous conditional push. Retire
/// its lease so that a delayed observation cannot finalize a later attempt.
pub(crate) fn moved(
    tx: &Transaction<'_>,
    lease: &Lease,
    entry: &mut Effect,
    now: Timestamp,
) -> Result<()> {
    if let Some(remote) = entry.observed.as_ref().and_then(|o| o.remote.as_ref())
        && entry.intent.expected_ref.as_ref() != Some(remote)
    {
        entry.finalized_at = Some(now);
        propagation::store(tx, entry)?;
        super::release(tx, lease, now)?;
    }
    Ok(())
}

pub(crate) fn blocked(
    tx: &mut Transaction<'_>,
    lease: &Lease,
    staging: &Commit,
    reason: &str,
    now: Timestamp,
) -> Result<()> {
    let (record, op) = authorize(tx, lease, now)?;
    if op != Operation::Reconcile
        || record.phase != Phase::Reconciling
        || super::unfinished(tx, record.pin.train)?.is_some()
    {
        return Err(reject(
            "only a reconciliation without a pending push can be blocked",
        ));
    }
    let head = &record.pin.head;
    let title = format!(
        "Repair staging after shipping train {} at {head}",
        record.pin.train.0
    );
    if !tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM tickets WHERE title=?1 AND status!='closed')",
        [&title],
        |r| r.get::<_, bool>(0),
    )? {
        let fields = TicketFields {
            title: Some(title),
            body: Some(format!(
                "The staging gate could not join {staging} with shipped master {head}. {reason}\n\nRepair the conflict on current staging and run the covering checks. Preserve the recorded staging decisions. The verifier will retry the merge."
            )),
            acceptance: Some(
                "The staging gate passes when the verifier joins the two histories.".into(),
            ),
            priority: Some(0),
            ticket_type: Some(TicketType::Bug),
            labels: Some(vec![
                "hub".into(),
                "tier:high".into(),
                "needs:fleet".into(),
                "train-reconciliation".into(),
            ]),
            ..Default::default()
        };
        let request = BatchRequest {
            preconditions: vec![],
            ops: vec![Edit::Create {
                fields,
                parent: None,
                deps: vec![],
                request_key: None,
            }],
        };
        if !matches!(
            batch::apply_automatic_in(tx, &request, "ignite", lease.writer.as_str(), now)?,
            batch::BatchOutcome::Applied(_)
        ) {
            return Err(reject("could not file the reconciliation conflict"));
        }
    }
    super::set_blocked(tx, lease, Some(reason.to_owned()), now)?;
    super::release(tx, lease, now)
}
