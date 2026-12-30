//! An earlier train excluded a landing that stayed on staging, so every later cut contains it
//! and must exclude it again. When a later landing changed the same lines, the inverse patch
//! conflicts. When a later landing needs the excluded one, a check that passes at the head fails
//! after the exclusion. In both cases the exclusion conflicts with later work, and
//! retrying at the same head can never succeed: release train 16 retried such an
//! exclusion on every round and verified nothing. The hub instead records the conflict, runs the
//! landing's original failing checks at that head (see `recheck`), and if they do not all pass, stops
//! handing out the exclusion at that head, and tells the deferred landing's owner. Dispatch
//! offers the owner's ticket as it offers a train repair for as long as the conflict holds the
//! train ([`holding_owner`]). It reads that from the train's record, so the ticket keeps its own
//! allocation and has its usual place again once the conflict is resolved. The owner resolves it by landing a fix, which the next cut verifies, or by nominating a
//! landing already in this cut that fixed the failure under another ticket. A nomination is an
//! operator remedy, so it is journaled, and it lifts the exclusion only once every canonical
//! verifier passes the original failing checks at this head (see `restoration::verified`).
//!
//! One failure can undo several landings: the culprit and the landings that use what it added.
//! Release train 62 undid three with one revert, and nominating a fix for the first only moved
//! the next train's conflict to the second. So one nomination covers every landing that the
//! same revert undid for the same evidence.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use ignite_core::ids::{Commit, MachineId, TicketId};
use ignite_core::protocol::tickets::{BatchRequest, Operation as Edit, Status, TicketFields};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{
    BranchDisposition::Removed, Disposition, ExclusionConflict, Lease, Record,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::json;

use super::restoration::landed_work;
use super::{authorize, dispositions, exclusions, groups, reject, save};
use crate::Result;
use crate::hub::{batch, tickets};

/// The owner ticket's metadata key naming the conflict it was told about, so a repeated report
/// adds no second comment.
const KEY: &str = "exclusion_conflict";

/// Selects the ticket that the newest train waits for because excluding its deferred landing
/// conflicted at the train's current head. It selects nothing once the head changes, the train
/// stops verifying, or a replacement for the landing is recorded, and while the landing's original
/// checks still run again.
pub const HOLDING_OWNER: &str = "
    SELECT json_extract(held.record_json,'$.exclusion_conflict.owner') FROM train_records held
    WHERE held.id = (SELECT max(id) FROM train_records)
      AND json_extract(held.record_json,'$.phase') IN ('verifying','repairing')
      AND json_extract(held.record_json,'$.exclusion_conflict.head')
          = json_extract(held.record_json,'$.pin.head')
      AND json_extract(held.record_json,'$.exclusion_conflict.recheck') IS NULL
      AND NOT EXISTS (
        SELECT 1 FROM train_dispositions d
        WHERE d.source = json_extract(held.record_json,'$.exclusion_conflict.source')
          AND d.replacement IS NOT NULL)";

/// The ticket that [`HOLDING_OWNER`] selects.
pub fn holding_owner(conn: &Connection) -> Result<Option<TicketId>> {
    conn.prepare_cached(HOLDING_OWNER)?
        .query_row([], |row| row.get::<_, String>(0))
        .optional()?
        .map(|id| super::parse("exclusion owner", &id))
        .transpose()
}

/// The exclusion of `source`, held by `lease`, conflicted with later work at the train's head.
pub(crate) fn conflicted(
    tx: &mut Transaction<'_>,
    lease: &Lease,
    source: &Commit,
    reason: &str,
    now: Timestamp,
) -> Result<()> {
    let (train, _) = authorize(tx, lease, now)?;
    hold(tx, train, source, reason, &lease.writer, now)
}

/// Holds the train until the owner of the deferred landing `source` resolves the conflict.
pub(super) fn hold(
    tx: &mut Transaction<'_>,
    mut train: Record,
    source: &Commit,
    reason: &str,
    machine: &MachineId,
    now: Timestamp,
) -> Result<()> {
    let deferred = earlier(tx, &train, source)?;
    let owner = deferred.owner.clone();
    let advice = instructions(tx, &train, &deferred)?;
    train.blocked = Some(format!(
        "The exclusion of {source} conflicts with later work at {}. {owner} owns its repair.\n{advice}",
        train.pin.head
    ));
    notify(
        tx,
        &train,
        &deferred,
        &format!("{reason}\n\n{advice}"),
        machine,
        now,
    )?;
    train.exclusion_conflict = Some(ExclusionConflict {
        source: source.clone(),
        head: train.pin.head.clone(),
        owner,
        reason: reason.to_owned(),
        recheck: None,
    });
    save(tx, &train)
}

fn excluded(conn: &Connection, train: &Record) -> Result<BTreeSet<Commit>> {
    Ok(exclusions(conn)?
        .into_iter()
        .chain(
            dispositions(conn, train.pin.train)?
                .into_iter()
                .filter(|d| matches!(d.train, Removed(_))),
        )
        .map(|d| d.source)
        .collect())
}

/// The most unconfirmed candidates that the advice lists.
const CANDIDATES: usize = 5;

/// The files of the landing that recorded `commit`, or none when no landing did.
fn changed_files(conn: &Connection, commit: &Commit) -> BTreeSet<String> {
    landed_work(conn, commit).map_or_else(
        |_| BTreeSet::new(),
        |(_, work)| work.files.into_iter().collect(),
    )
}

/// A ticket can land more than once. Match the recorded fixing commit to its
/// group in this cut, even when a different commit ends the bundle.
fn instructions(conn: &Connection, train: &Record, deferred: &Disposition) -> Result<String> {
    let source = &deferred.source;
    let owner = &deferred.owner;
    let members = groups(conn, train.pin.train)?;
    let start = members
        .iter()
        .position(|g| g.receipt == *source)
        .map_or(0, |i| i + 1);
    let excluded = excluded(conn, train)?;
    let later: Vec<_> = members[start..]
        .iter()
        .filter(|g| g.receipt != *source && !excluded.contains(&g.receipt))
        .collect();
    let mut by_commit = BTreeMap::new();
    for group in &later {
        for commit in &group.commits {
            by_commit.insert(commit.as_str(), *group);
        }
    }
    let mut fixes = conn.prepare(
        "SELECT ticket, fixing_commit FROM check_fix_history
         WHERE check_name=?1 AND fixing_commit IS NOT NULL AND outcome != 'none'",
    )?;
    let mut matches = BTreeMap::new();
    let mut checks = BTreeSet::new();
    for key in &deferred.evidence {
        let platform = key.platform.map_or("portable", |os| os.as_str());
        checks.insert(format!("{} ({platform})", key.check));
        let mut rows = fixes.query([key.check.as_str()])?;
        while let Some(row) = rows.next()? {
            let ticket: String = row.get(0)?;
            let commit: String = row.get(1)?;
            if let Some(group) = by_commit.get(commit.as_str())
                && group.tickets.iter().any(|(id, _)| id.as_str() == ticket)
            {
                matches
                    .entry(&group.receipt)
                    .or_insert_with(BTreeSet::new)
                    .insert(format!("{ticket} for {}", key.check));
            }
        }
    }
    let checks = checks.into_iter().collect::<Vec<_>>().join(", ");
    let mut advice = format!(
        "Every canonical verifier must finish at head {}. The exclusion lifts only when \
         the original checks all pass on their required platforms ({checks}).\n",
        train.pin.head
    );
    for (receipt, fixes) in &matches {
        let fixes = fixes.iter().cloned().collect::<Vec<_>>().join(", ");
        let _ = writeln!(advice, "Possible repair in this cut: {receipt} ({fixes}).");
    }
    let changed = changed_files(conn, source);
    let candidates: Vec<_> = later
        .iter()
        .rev()
        .filter(|g| !matches.contains_key(&g.receipt))
        .filter(|g| !changed_files(conn, &g.receipt).is_disjoint(&changed))
        .take(CANDIDATES)
        .collect();
    if !candidates.is_empty() {
        let _ = writeln!(
            advice,
            "Unconfirmed: these later landings in this cut changed a file that {source} \
             changed (newest first). None is recorded as a fix."
        );
        for group in candidates {
            let tickets = group.tickets.iter().map(|(id, _)| id.as_str());
            let tickets = tickets.collect::<Vec<_>>().join(", ");
            let _ = writeln!(advice, "- {} ({tickets})", group.receipt);
        }
    }
    let mut receipts = matches.keys();
    let receipt = match (receipts.next(), receipts.next()) {
        (Some(only), None) => only.as_str(),
        _ => "<receipt>",
    };
    let _ = write!(
        advice,
        "If you confirm a landing in this cut fixed the failure, nominate it with \
         `ignite train nominate {source} {receipt} --owner {owner} --reason \"<why it fixes it>\"`. \
         Otherwise land the fix under {owner}. The next train verifies it as the replacement."
    );
    Ok(advice)
}

/// Record `receipt` as the replacement for the deferred landing `source`, and for every other
/// landing that the same revert undid for the same evidence and that has no replacement. Returns
/// those other landings with their owners. The caller checked the pin and the phase, and
/// journals the remedy and one more for each covered landing, which [`nominated`] reads.
pub(super) fn nominate(
    tx: &Transaction<'_>,
    train: &mut Record,
    source: &Commit,
    receipt: &Commit,
    owner: &TicketId,
) -> Result<Vec<(Commit, TicketId)>> {
    let deferred = earlier(tx, train, source)?;
    if deferred.owner != *owner {
        return Err(reject(&format!(
            "{} owns the deferred landing {source}, not {owner}",
            deferred.owner
        )));
    }
    if tickets::load(tx, owner.as_str())?.is_none_or(|t| t.status == Status::Closed) {
        return Err(reject("the owner of the deferred landing is closed"));
    }
    let members = groups(tx, train.pin.train)?;
    let at = |c: &Commit| members.iter().position(|g| g.receipt == *c);
    let Some(position) = at(receipt) else {
        return Err(reject("the nominated receipt is not in this train's cut"));
    };
    if receipt == source || at(source).is_some_and(|original| original >= position) {
        return Err(reject(
            "the nominated receipt must land after the deferred landing",
        ));
    }
    if excluded(tx, train)?.contains(receipt) {
        return Err(reject("the nominated receipt is itself excluded"));
    }
    if let Some(saved) = replacement(tx, source)? {
        return Err(reject(&format!(
            "the deferred landing {source} already has the replacement {saved}"
        )));
    }
    let mut covered = Vec::new();
    for other in exclusions(tx)? {
        if other.source != *source
            && other.source != *receipt
            && other.pin.train != train.pin.train
            && matches!(other.train, Removed(_))
            && other.train == deferred.train
            && same_evidence(&other, &deferred)
            && at(&other.source).is_none_or(|original| original < position)
            && replacement(tx, &other.source)?.is_none()
        {
            covered.push((other.source, other.owner));
        }
    }
    for landing in std::iter::once(source).chain(covered.iter().map(|(c, _)| c)) {
        tx.execute(
            "UPDATE train_dispositions SET replacement=?1 WHERE source=?2 AND excluded
             AND train=(SELECT min(train) FROM train_dispositions WHERE source=?2 AND excluded)",
            params![receipt.as_str(), landing.as_str()],
        )?;
        if train
            .exclusion_conflict
            .as_ref()
            .is_some_and(|c| c.source == *landing)
        {
            train.exclusion_conflict = None;
            train.blocked = None;
        }
    }
    save(tx, train)?;
    Ok(covered)
}

/// The replacement of `source`. It lives on the row of the train that first excluded the
/// source, where an owner's own landing records it too (`restoration::landed`).
fn replacement(conn: &Connection, source: &Commit) -> Result<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT replacement FROM train_dispositions WHERE source=?1 AND excluded
             ORDER BY train LIMIT 1",
            [source.as_str()],
            |r| r.get(0),
        )
        .optional()?
        .flatten())
}

fn same_evidence(a: &Disposition, b: &Disposition) -> bool {
    a.evidence.iter().all(|k| b.evidence.contains(k))
        && b.evidence.iter().all(|k| a.evidence.contains(k))
}

/// Whether a journaled nomination by `owner` names `receipt` as the replacement for `source`.
pub(super) fn nominated(
    conn: &Connection,
    source: &Commit,
    receipt: &Commit,
    owner: &TicketId,
) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM train_remedies
           WHERE json_extract(remedy_json,'$.remedy.nominate.source')=?1
             AND json_extract(remedy_json,'$.remedy.nominate.receipt')=?2
             AND json_extract(remedy_json,'$.remedy.nominate.owner')=?3)",
        params![source.as_str(), receipt.as_str(), owner.as_str()],
        |r| r.get(0),
    )?)
}

/// The latest decision of an earlier train that excluded `source`.
fn earlier(conn: &Connection, train: &Record, source: &Commit) -> Result<Disposition> {
    exclusions(conn)?
        .into_iter()
        .find(|d| d.source == *source && d.pin.train != train.pin.train)
        .ok_or_else(|| reject("no earlier train excluded that receipt"))
}

/// Tell the owner the ways to resolve the conflict, reopening its ticket if it was closed. A ticket already told about this head and source is left as it is.
fn notify(
    tx: &mut Transaction<'_>,
    train: &Record,
    deferred: &Disposition,
    reason: &str,
    machine: &MachineId,
    now: Timestamp,
) -> Result<()> {
    let source = &deferred.source;
    let head = &train.pin.head;
    let owner = deferred.owner.as_str();
    let marker = json!({"train": train.pin.train.0, "head": head, "source": source});
    let ticket = tickets::load(tx, owner)?
        .ok_or_else(|| reject("the deferred landing's owner ticket is missing"))?;
    if ticket.metadata.get(KEY) == Some(&marker) {
        return Ok(());
    }
    let text = format!(
        "Release train {} cannot exclude the deferred landing {source} at head {head}, \
         because the exclusion conflicts with later work. The train is held until this \
         ticket resolves it. Until then it is offered ahead of other work whatever its allocation.\n{reason}",
        train.pin.train.0,
    );
    let mut ops = Vec::new();
    let closed = ticket.status == Status::Closed;
    if closed {
        ops.push(Edit::Reopen {
            id: owner.to_owned(),
        });
    }
    ops.push(Edit::Update {
        id: owner.to_owned(),
        set: closed.then(|| TicketFields {
            assignee: Some(None),
            ..TicketFields::default()
        }),
        add_labels: vec![],
        remove_labels: vec![],
        set_meta: BTreeMap::from([(KEY.to_owned(), marker)]),
        unset_meta: vec![],
    });
    ops.push(Edit::Comment {
        id: owner.to_owned(),
        text,
    });
    let request = BatchRequest {
        preconditions: vec![],
        ops,
    };
    match batch::apply_automatic_in(tx, &request, "ignite", machine.as_str(), now)? {
        batch::BatchOutcome::Applied(_) => Ok(()),
        batch::BatchOutcome::Conflict(_) => Err(reject(
            "could not tell the owner of the conflicting exclusion",
        )),
    }
}
