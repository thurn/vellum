//! An ordinary staging landing nominates a replacement. Only the canonical
//! verdicts for a cut containing that receipt can lift the exclusion.

use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::hub::ResultKey;
use ignite_core::tipround::shared::train::{
    BranchDisposition::{Applied, Pending, Removed, Retained},
    Disposition, Evidence, LandingGroup, Mutation, Operation, Record, TrainId,
};
use rusqlite::{Connection, Transaction, params};

use super::{decode, dispositions, exclusions, groups, json, reject, sql_id};
use crate::Result;

/// The original train repair is temporary. Replace it once, in the same
/// transaction that opens the ordinary staging ticket.
pub fn transfer(tx: &Transaction<'_>, decision: &Disposition, owner: TicketId) -> Result<()> {
    let mut assigned = decision.clone();
    assigned.owner = owner;
    if tx.execute(
        "UPDATE train_dispositions SET disposition_json=?1
         WHERE train=?2 AND source=?3 AND excluded AND disposition_json=?4",
        params![
            json(&assigned)?,
            sql_id(decision.pin.train.0)?,
            decision.source.as_str(),
            json(decision)?
        ],
    )? != 1
    {
        return Err(reject("the deferred landing changed before handoff"));
    }
    Ok(())
}

pub fn landed(
    tx: &Transaction<'_>,
    owner: &TicketId,
    source: &Commit,
    receipt: &Commit,
) -> Result<()> {
    if source == receipt
        || tx.execute(
            "UPDATE train_dispositions SET replacement=?1 WHERE source=?2 AND excluded
         AND json_extract(disposition_json,'$.owner')=?3 AND replacement IS NULL
         AND train=(SELECT min(train) FROM train_dispositions WHERE source=?2)",
            params![receipt.as_str(), source.as_str(), owner.as_str()],
        )? != 1
    {
        return Err(reject("the landing does not own this deferred change"));
    }
    Ok(())
}

#[derive(Default)]
pub(crate) struct Plan {
    pub pending_staging: bool,
    pub undo: Vec<LandingGroup>,
    carried: Vec<Disposition>,
    trials: Vec<(Disposition, Commit)>,
}

impl Plan {
    pub fn operation(&self) -> Option<Operation> {
        self.undo
            .first()
            .map(|g| Operation::Exclude(g.receipt.clone()))
    }

    pub fn rechecks(&self) -> Vec<ResultKey> {
        self.trials
            .iter()
            .flat_map(|(d, _)| d.evidence.iter().cloned())
            .collect()
    }

    pub fn ready(&self) -> bool {
        self.undo.is_empty() && !self.pending_staging
    }
}

/// Read membership from the original cut, even after a new landing overwrote
/// the ticket's last commits. A late repair cannot change a running cut.
pub(crate) fn plan(conn: &Connection, id: TrainId) -> Result<Plan> {
    let mut plan = Plan::default();
    let deferred = exclusions(conn)?;
    if deferred.is_empty() {
        return Ok(plan);
    }
    let mut originals = Vec::new();
    let mut query = conn.prepare_cached(
        "SELECT g.train,g.position,g.group_json,d.replacement FROM train_groups g
         JOIN train_dispositions d ON d.train=g.train AND d.source=g.receipt
         WHERE g.receipt=?1 ORDER BY g.train LIMIT 1",
    )?;
    let members = groups(conn, id)?;
    let current = dispositions(conn, id)?;
    for d in deferred {
        if d.pin.train == id {
            plan.pending_staging |= d.staging == Pending;
            continue;
        }
        let (train, position, group, replacement) = query.query_row([d.source.as_str()], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
            ))
        })?;
        if let Some(g) = members
            .iter()
            .find(|g| Some(g.receipt.as_str()) == replacement.as_deref())
        {
            // The owner landed the replacement, or nominated another ticket's landing.
            if !g.tickets.iter().any(|(ticket, _)| ticket == &d.owner)
                && !super::nomination::nominated(conn, &d.source, &g.receipt, &d.owner)?
            {
                return Err(reject("the replacement receipt lost its repair ticket"));
            }
            if !current
                .iter()
                .any(|other| other.source == g.receipt && matches!(other.train, Removed(_)))
            {
                plan.trials.push((d, g.receipt.clone()));
                continue;
            }
        }
        match d.staging {
            Retained => originals.push((train, position, decode::<LandingGroup>(&group)?, d)),
            Removed(_) => {}
            _ => return Err(reject("a prior exclusion has no final staging decision")),
        }
    }
    originals.sort_by_key(|(train, position, ..)| (*train, *position));
    for (_, _, group, decision) in originals {
        plan.undo.push(group);
        plan.carried.push(decision);
    }
    Ok(plan)
}

fn record(tx: &Transaction<'_>, train: &Record, mut d: Disposition) -> Result<()> {
    d.pin = train.pin.clone();
    tx.execute(
        "INSERT INTO train_dispositions(train,source,excluded,disposition_json) VALUES(?1,?2,?3,?4)",
        params![sql_id(train.pin.train.0)?, d.source.as_str(), d.verified_replacement.is_none(), json(&d)?],
    )?;
    Ok(())
}

pub(super) fn observed(tx: &Transaction<'_>, train: &Record, mutation: &Mutation) -> Result<()> {
    let plan = plan(tx, train.pin.train)?;
    if plan.operation().as_ref() != Some(&mutation.operation) {
        return Err(reject("the exclusion does not match the recorded groups"));
    }
    for mut d in plan.carried {
        d.train = Removed(mutation.target.clone());
        record(tx, train, d)?;
    }
    Ok(())
}

/// Called only after every canonical verifier completed the same generation
/// with no failures. A renamed, missing or switched-off check is not a pass.
pub(crate) fn verified(tx: &Transaction<'_>, train: &Record, all: &[Evidence]) -> Result<()> {
    let plan = plan(tx, train.pin.train)?;
    if !plan.ready() {
        return Err(reject("deferred work still needs a branch decision"));
    }
    for (mut d, receipt) in plan.trials {
        if d.evidence.is_empty()
            || !d.evidence.iter().all(|key| {
                all.iter().any(|e| {
                    e.passed
                        .iter()
                        .any(|k| k.check == key.check && k.platform == key.platform)
                })
            })
        {
            return Err(reject(
                "the replacement lacks a pass for the original failure",
            ));
        }
        d.train = Applied(receipt.clone());
        d.staging = Applied(receipt.clone());
        d.verified_replacement = Some(receipt);
        record(tx, train, d)?;
    }
    Ok(())
}
