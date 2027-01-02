//! An ordinary staging landing nominates a replacement. Only the canonical
//! verdicts for a cut containing that receipt can lift the exclusion.

use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::hub::ResultKey;
use ignite_core::protocol::tickets::LandedWork;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{
    BranchDisposition::{Applied, Pending, Removed, Retained},
    Disposition, Evidence, LandingGroup, Mutation, Operation, Phase, Record, TrainId,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};

use crate::hub::{results::parse, retirements};

use super::{decode, dispositions, exclusions, groups, json, reject, save, sql_id, status};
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
    now: Timestamp,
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
    retire_held_if_replaced(tx, now)?;
    Ok(())
}

/// If the active train is held on an exclusion conflict whose deferred landing now has an
/// accepted replacement on `staging` outside the train's cut, retire the held train so the next
/// train can cut from `staging` and verify the replacement. Returns `true` when it retired one.
pub fn retire_held_if_replaced(tx: &Transaction<'_>, now: Timestamp) -> Result<bool> {
    let Some(mut train) = status(tx)?.active else {
        return Ok(false);
    };
    if train.phase != Phase::Verifying {
        return Ok(false);
    }
    let Some(conflict) = &train.exclusion_conflict else {
        return Ok(false);
    };
    if conflict.recheck.is_some() || conflict.head != train.pin.head {
        return Ok(false);
    }
    if super::unfinished(tx, train.pin.train)?.is_some() {
        return Ok(false);
    }
    let Some(receipt) = first_replacement(tx, &conflict.source)? else {
        return Ok(false);
    };
    let receipt_commit = Commit::new(receipt.clone())
        .map_err(|e| reject(&format!("invalid replacement commit {receipt}: {e}")))?;
    if groups(tx, train.pin.train)?
        .iter()
        .any(|g| g.receipt == receipt_commit)
    {
        return Ok(false);
    }
    // Drop any carried-exclusion dispositions recorded only for this unshipped train so the
    // earlier train's exclusion remains the latest row for `exclusions()`.
    tx.execute(
        "DELETE FROM train_dispositions WHERE train=?1",
        params![sql_id(train.pin.train.0)?],
    )?;
    train.retired = true;
    train.exclusion_conflict = None;
    train.blocked = None;
    super::transition(tx, &mut train, Phase::Complete, now)?;
    Ok(true)
}

/// The deferred landing whose repair `owner` still owes: the newest decision for its source
/// excluded it and names `owner`, and nobody recorded a replacement for it.
pub fn owed(conn: &Connection, owner: &TicketId) -> Result<Option<Disposition>> {
    for d in exclusions(conn)? {
        if d.owner == *owner && first_replacement(conn, &d.source)?.is_none() {
            return Ok(Some(d));
        }
    }
    Ok(None)
}

/// The replacement recorded on the row of the train that first excluded `source`, where
/// [`landed`] and a nomination record it.
fn first_replacement(conn: &Connection, source: &Commit) -> Result<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT replacement FROM train_dispositions WHERE source=?1
             AND train=(SELECT min(train) FROM train_dispositions WHERE source=?1)",
            [source.as_str()],
            |r| r.get::<_, Option<String>>(0),
        )
        .optional()?
        .flatten())
}

/// `ignite close` of `owner`, in the close's transaction. Only a landing by the owner names a
/// replacement for a deferred landing ([`landed`]), so a ticket that owes one and closed without
/// landing would leave the exclusion in force forever: on 2026-12-19 every later train had to
/// revert the deferred landing again, and the revert conflicted with later staging work. Such a
/// close is refused unless it names, with `replaced_by`, a commit of the staging landing that
/// already repaired the failure. That landing's receipt then becomes the replacement, which the
/// next train containing it verifies against the original failing checks.
pub fn close(tx: &Transaction<'_>, owner: &TicketId, replaced_by: Option<&Commit>) -> Result<()> {
    super::adaptation::close(tx, owner, replaced_by)?;
    let Some(deferred) = owed(tx, owner)? else {
        return Ok(());
    };
    let source = &deferred.source;
    let Some(fix) = replaced_by else {
        let checks = deferred
            .evidence
            .iter()
            .map(|k| k.check.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        return Err(reject(&format!(
            "{owner} owns the repair of {source}. Release train {} excluded that landing from \
             the release because {checks} failed, and it stays on staging, so every later train \
             must exclude it again until a repair passes {checks}. Land the repair with `ignite \
             land`, or, if a landing already on staging repaired it, run `ignite close -m \
             \"<reason>\" --replaced-by <commit>` with a commit of that landing.",
            deferred.pin.train.0
        )));
    };
    let (ticket, receipt) = landing_of(tx, fix)?;
    match (accepted_at(tx, source)?, accepted_at(tx, &receipt)?) {
        (Some(original), Some(repair)) if repair > original => {}
        _ => {
            return Err(reject(&format!(
                "the landing {receipt} of {ticket} did not land on staging after {source}, so it \
                 cannot repair it"
            )));
        }
    }
    if exclusions(tx)?.iter().any(|d| d.source == receipt) {
        return Err(reject(&format!("the landing {receipt} is itself excluded")));
    }
    replaced(tx, source, owner, &ticket, &receipt)
}

/// A release train's proof that a landing an earlier train excluded has shipped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shipped {
    /// The newest decision about the excluded landing, which names the verified replacement.
    pub decision: Disposition,
    /// The commits of that replacement, oldest first. Empty when the excluded landing passed its
    /// original checks unchanged and so stands as its own replacement.
    pub replacement: Vec<Commit>,
}

/// The proof that `source`, which train `excluded_by` excluded and whose repair `owner` owns, has
/// shipped: the newest decision about it verified a replacement on a later train, and that train
/// has moved the release branch. `None` when a still later train excluded it or its replacement
/// again, or when the replacement is only nominated or still under verification.
pub fn shipped(
    conn: &Connection,
    excluded_by: TrainId,
    source: &Commit,
    owner: &TicketId,
) -> Result<Option<Shipped>> {
    let newest: Option<String> = conn
        .query_row(
            "SELECT disposition_json FROM train_dispositions WHERE source=?1
             ORDER BY train DESC LIMIT 1",
            [source.as_str()],
            |r| r.get(0),
        )
        .optional()?;
    let Some(decision) = newest
        .map(|text| decode::<Disposition>(&text))
        .transpose()?
    else {
        return Ok(None);
    };
    let Some(receipt) = decision.verified_replacement.clone() else {
        return Ok(None);
    };
    let train = decision.pin.train;
    let promoted = super::record(conn, train)?.is_some_and(|record| {
        !record.retired
            && record.pin.head == decision.pin.head
            && matches!(record.phase, Phase::Reconciling | Phase::Complete)
    });
    if !promoted
        || train <= excluded_by
        || decision.owner != *owner
        || exclusions(conn)?.iter().any(|d| d.source == receipt)
    {
        return Ok(None);
    }
    let replacement = if receipt == *source {
        Vec::new()
    } else {
        let Some(group) = groups(conn, train)?
            .into_iter()
            .find(|g| g.receipt == receipt)
        else {
            return Ok(None);
        };
        group.commits
    };
    Ok(Some(Shipped {
        decision,
        replacement,
    }))
}

/// Make `new_owner`'s landing `receipt` the replacement for the deferred landing `source` that
/// `old_owner` owned. A train then verifies it as it verifies an owner's own landing.
pub fn replaced(
    tx: &Transaction<'_>,
    source: &Commit,
    old_owner: &TicketId,
    new_owner: &TicketId,
    receipt: &Commit,
) -> Result<()> {
    if source == receipt
        || tx.execute(
            "UPDATE train_dispositions SET replacement=?1 WHERE source=?2 AND excluded
         AND json_extract(disposition_json,'$.owner')=?3 AND replacement IS NULL
         AND train=(SELECT min(train) FROM train_dispositions WHERE source=?2)",
            params![receipt.as_str(), source.as_str(), old_owner.as_str()],
        )? != 1
    {
        return Err(reject(
            "the closing ticket does not own this deferred change",
        ));
    }
    // `plan` accepts a replacement only from a landing by the owner of the newest decision, so
    // every decision of this deferral names the new owner.
    let rows = {
        let mut query = tx.prepare(
            "SELECT train,disposition_json FROM train_dispositions WHERE source=?1 AND excluded",
        )?;
        query
            .query_map([source.as_str()], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?
    };
    for (train, text) in rows {
        let mut d: Disposition = decode(&text)?;
        if d.owner == *old_owner {
            d.owner = new_owner.clone();
            tx.execute(
                "UPDATE train_dispositions SET disposition_json=?1 WHERE train=?2 AND source=?3",
                params![json(&d)?, train, source.as_str()],
            )?;
        }
    }
    if !exclusions(tx)?
        .iter()
        .any(|d| d.source == *source && d.owner == *new_owner)
    {
        return Err(reject("the deferred change kept another owner"));
    }
    // A train held because excluding `source` conflicted can verify the replacement at once
    // when its cut contains it, as after a nomination.
    if let Some(mut train) = status(tx)?.active
        && train
            .exclusion_conflict
            .as_ref()
            .is_some_and(|c| c.source == *source)
        && groups(tx, train.pin.train)?
            .iter()
            .any(|g| g.receipt == *receipt)
    {
        train.exclusion_conflict = None;
        train.blocked = None;
        save(tx, &train)?;
    }
    Ok(())
}

/// The ticket whose landing recorded `commit`, which may be abbreviated, and that landing's
/// receipt (its last commit). A commit recorded by two landings belongs to the later one.
pub(super) fn landing_of(conn: &Connection, commit: &Commit) -> Result<(TicketId, Commit)> {
    let (ticket, landed) = landing_record(conn, commit)?;
    let landed: serde_json::Value = decode(&landed)?;
    let receipt = landed["commits"]
        .as_array()
        .and_then(|commits| commits.last())
        .and_then(|c| c.as_str())
        .ok_or_else(|| reject("the landing records no commits"))?;
    Ok((ticket, parse("receipt", receipt)?))
}

/// The landing that recorded `commit`, with its ticket.
pub(super) fn landed_work(conn: &Connection, commit: &Commit) -> Result<(TicketId, LandedWork)> {
    let (ticket, landed) = landing_record(conn, commit)?;
    Ok((ticket, decode(&landed)?))
}

fn landing_record(conn: &Connection, commit: &Commit) -> Result<(TicketId, String)> {
    const CURRENT: &str = "SELECT c.value, t.id, t.landed_at, t.landed
         FROM tickets t, json_each(t.landed, '$.commits') c
         WHERE t.landed IS NOT NULL AND c.value LIKE ?1 || '%' ORDER BY 3";
    // A ticket that landed again replaced `tickets.landed`; its history keeps every landing.
    const EARLIER: &str = "SELECT c.value, h.ticket,
           COALESCE(json_extract(h.change, '$.landed_at[1]'), h.at),
           json_extract(h.change, '$.landed[1]')
         FROM history h, json_each(h.change, '$.landed[1].commits') c
         WHERE json_type(h.change, '$.landed[1]') = 'object' AND c.value LIKE ?1 || '%'
         ORDER BY 3";
    let read = |sql: &str| -> Result<Vec<(String, String, String)>> {
        let mut query = conn.prepare(sql)?;
        let rows = query
            .query_map([commit.as_str()], |r| Ok((r.get(0)?, r.get(1)?, r.get(3)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    };
    let mut rows = read(CURRENT)?;
    if rows.is_empty() {
        rows = read(EARLIER)?;
    }
    let mut matched: Vec<&str> = rows.iter().map(|(c, ..)| c.as_str()).collect();
    matched.sort_unstable();
    matched.dedup();
    if matched.len() > 1 {
        return Err(reject(&format!(
            "{commit} names more than one landed commit"
        )));
    }
    let Some((_, ticket, landed)) = rows.last() else {
        return Err(reject(&format!("no landing recorded the commit {commit}")));
    };
    Ok((parse("ticket", ticket)?, landed.clone()))
}

/// When the hub accepted the landing whose receipt is `receipt` onto staging.
pub(super) fn accepted_at(conn: &Connection, receipt: &Commit) -> Result<Option<Timestamp>> {
    let text: Option<String> = conn
        .query_row(
            "SELECT accepted_at FROM candidate_receipts WHERE commit_sha=?1",
            [receipt.as_str()],
            |r| r.get(0),
        )
        .optional()?
        .flatten();
    text.map(|t| {
        Timestamp::parse(&t).map_err(|_| reject("a receipt's acceptance time is malformed"))
    })
    .transpose()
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

    /// The decisions of the landings in `undo`, in the same order.
    pub fn deferred(&self) -> &[Disposition] {
        &self.carried
    }

    /// Whether the train's own tree is final, so its head can be verified and repaired. A revert
    /// that `staging` still waits for changes nothing in the train.
    pub fn verifiable(&self) -> bool {
        self.undo.is_empty()
    }

    /// Whether the train can ship: `staging` has its own decision for each removed landing too.
    pub fn ready(&self) -> bool {
        self.verifiable() && !self.pending_staging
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
        // Its exclusion conflicted, and its original checks passed at this train's head. The
        // landing stands as its own replacement.
        if d.staging == Retained && super::recheck::passed(conn, id, &d.source)? {
            let source = d.source.clone();
            plan.trials.push((d, source));
            continue;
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
/// with no failures. Each original failing check needs a pass at this head, unless the
/// replacement itself deleted or renamed the check: its landing retired it, and no verifier
/// lists it any more. No round can pass such a check, and requiring one refused release train 57
/// for good on December 28, after every check it required passed. Any other missing or
/// switched-off check is not a pass.
pub(crate) fn verified(tx: &Transaction<'_>, train: &Record, all: &[Evidence]) -> Result<()> {
    let plan = plan(tx, train.pin.train)?;
    if !plan.ready() {
        return Err(reject("deferred work still needs a branch decision"));
    }
    for (mut d, receipt) in plan.trials {
        if d.evidence.is_empty() {
            return Err(reject("the deferred landing records no original failure"));
        }
        for key in &d.evidence {
            let passed = all.iter().any(|e| {
                e.passed
                    .iter()
                    .any(|k| k.check == key.check && k.platform == key.platform)
            });
            let listed = all.iter().any(|e| {
                !e.listing_complete
                    || e.required
                        .iter()
                        .chain(&e.deferred)
                        .any(|k| k.check == key.check)
            });
            if !passed && (listed || !retirements::retired_by(tx, key.check.as_str(), &receipt)?) {
                return Err(reject(&format!(
                    "the replacement {receipt} lacks a pass for the original failure {}",
                    key.check
                )));
            }
        }
        d.train = Applied(receipt.clone());
        d.staging = Applied(receipt.clone());
        d.verified_replacement = Some(receipt);
        record(tx, train, d)?;
    }
    Ok(())
}
