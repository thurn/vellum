//! Closing the tickets the hub filed by itself once the fault they report has cleared.
//!
//! Upkeep notices each fault on every pass, and without this it never noticed one clearing, so
//! tickets for faults long gone piled up for a person to check by hand, and a released one could
//! send a worker after a fault that no longer existed.
//!
//! For faults reported from sightings, upkeep asks [`clearing_kinds::verdict`] whether the
//! fault still holds and applies the waiting period below. Regression tickets use verified
//! check results instead and are settled by [`regressions::settle`].
//!
//! - A ticket in progress gets a comment when its fault first clears.
//! - A ticket that a person commented on or edited is left alone. A release from pending
//!   approval does not count, and automated actors (filers, upkeep, dispatch, and worker or
//!   vizier sessions) do not block auto-closing once the ticket is unclaimed and its fault clears.
//! - A new ticket still in its settle window ([`filing::SETTLE_SECONDS`] after filing, while
//!   `defer_until` keeps workers from claiming it) closes as soon as its fault clears.
//! - Otherwise the fault must stay clear for [`HOLD_SECONDS`], or [`RETURNED_HOLD_SECONDS`]
//!   if it has come back since an automatic close.
//! - A ticket filed to wait before a worker may claim it (`defer_until`) whose fault clears
//!   keeps waiting until [`CLOSE_MARGIN_SECONDS`] after the hold above ends, so no worker
//!   starts on a fault seen to be gone. A wait that ended with the hold let a worker claim the
//!   ticket in the seconds before the pass that would have closed it.
//!   That holds also when the clear is first seen after the wait has ended: a `counts` ticket
//!   whose checks reported again ten minutes after its hour ran out was claimed two minutes
//!   later, and its worker found nothing to do. If the fault comes back before the ticket
//!   closes, the ticket gets back the wait it was filed with ([`CLEAR_DEFERRED_KEY`]).
//! - A fault that returns within [`filing::REOPEN_SECONDS`] reopens the ticket.
//! - An open ticket whose worker saved a repair that was ready to land, and gave it back
//!   because the landing was refused, is never closed here (`holds_saved_landing`). Its
//!   fault clearing says nothing about whether the repair is still needed. During one
//!   emergency pause, upkeep closed a loop ticket an hour after the loop's next good round,
//!   and its regression test and fix were left only on the saved branch, which no worker was
//!   then offered. The ticket instead gets one comment and stays open, so the next worker
//!   after the pause lands the branch or closes the ticket if a later change replaced it.
//!
//! Tickets filed before tickets recorded their fault get it here when their signature is one
//! upkeep can rebuild from a subject it can list (an epic, a ticket, a machine or a fixed
//! subject); the rest are marked as not watched.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, Transaction, TransactionBehavior};
use serde_json::{Value, json};

use ignite_core::protocol::tickets::{
    BatchRequest, Operation, Precondition, Status, Ticket, TicketFields,
};
use ignite_core::time::Timestamp;
use ignite_store::Result;
use ignite_store::hub::batch::{self, BatchOutcome};
use ignite_store::hub::{fleet, tickets};

use super::clearing_kinds::{self, Fault, Verdict, World};
use super::filing::{
    self, AUTO_CLOSED_KEY, CLEARED_SINCE_KEY, FAULT_KEY, FILERS_KEY, RETURNS_KEY, SETTLE_UNTIL_KEY,
    STATUS_BEFORE_KEY, UPKEEP, strings,
};
use super::signature::Signature;
use super::{justiciar, regressions};
use crate::routes::dispatch::{SAVED_BRANCH, SAVED_FILES, is_landing_retry};
use crate::routes::tip_rounds as rounds_route;

/// How long a fault must stay clear before its ticket closes.
pub const HOLD_SECONDS: f64 = 3_600.0;

/// How long a fault that came back once after an automatic close must stay clear.
pub const RETURNED_HOLD_SECONDS: f64 = 86_400.0;

/// How much longer than its hold a clearing ticket stays unclaimable, so that the pass that
/// closes it comes first even when passes are slow.
const CLOSE_MARGIN_SECONDS: f64 = 3_600.0;

/// The ticket metadata key that holds the `defer_until` a ticket had before upkeep extended it
/// to the end of its clearing hold (`null` for none), so that a fault that comes back restores it.
pub const CLEAR_DEFERRED_KEY: &str = "ignite_clear_deferred";

/// The ticket metadata key that records that a worker's ticket was told its fault cleared.
pub const NOTED_KEY: &str = "ignite_cleared_noted";

/// The words every automatic close reason starts with.
pub const CLOSE_PREFIX: &str = "Ignite closed this ticket because";

/// Closes each watched ticket whose fault has stayed clear long enough; returns the tickets
/// closed.
pub fn close_cleared(conn: &mut Connection, now: Timestamp) -> Result<Vec<String>> {
    backfill(conn, now)?;
    let world = World::load(conn, now)?;
    let mut closed = regressions::settle(conn, now)?;
    closed.extend(justiciar::close_held_open_caught_up(conn, now)?);
    for id in watched(conn)? {
        let Some(ticket) = tickets::load(conn, &id)? else {
            continue;
        };
        let verdict = match Fault::of(&ticket.metadata) {
            Some(fault) => clearing_kinds::verdict(conn, &world, &fault, &ticket)?,
            None => Verdict::Unwatched,
        };
        // A worker in the middle of the ticket is told, whoever else touched it.
        let working = ticket.status == Status::InProgress
            && matches!(verdict, Verdict::Cleared(_) | Verdict::ConfirmedClear(_));
        if verdict == Verdict::Unwatched || (!working && touched(conn, &ticket)?) {
            continue;
        }
        if act(conn, &ticket, verdict, now)? {
            closed.push(id);
        }
    }
    Ok(closed)
}

/// Acts on one daemon-reported ticket's verdict at once, as [`close_cleared`] would at its next
/// pass, for a fault whose recovery lets a worker claim the ticket within that minute.
pub(super) fn settle_one(conn: &mut Connection, id: &str, now: Timestamp) -> Result<()> {
    let Some(ticket) = tickets::load(conn, id)? else {
        return Ok(());
    };
    let Some(fault) = Fault::of(&ticket.metadata) else {
        return Ok(());
    };
    let Some((name, machine)) = fault.subject.rsplit_once('@') else {
        return Ok(());
    };
    let verdict = justiciar::daemon_verdict(name, machine, &ticket);
    if ticket.status == Status::InProgress || !touched(conn, &ticket)? {
        act(conn, &ticket, verdict, now)?;
    }
    Ok(())
}

/// Every open ticket that records a fault upkeep watches.
fn watched(conn: &Connection) -> Result<Vec<String>> {
    let mut select = conn.prepare(
        "SELECT id FROM tickets
         WHERE status != 'closed' AND json_extract(metadata, '$.ignite_fault.category') != ''
         ORDER BY id",
    )?;
    let ids = select
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    Ok(ids)
}

/// Whether a person commented on or edited the ticket. A release, which only moves it from
/// `pending_approval` to `open`, does not count. Automated actors (the ticket's filers, upkeep,
/// dispatch, and `cli-`/`cloud-` worker or vizier sessions) do not count either: a vizier
/// adjusting a label or another worker noting a fix on staging must not keep an unclaimed ticket
/// open after its fault clears. For a ticket reopened by a filer or upkeep, only comments and
/// history after the latest such reopen count.
pub(crate) fn touched(conn: &Connection, ticket: &Ticket) -> Result<bool> {
    let mut reopeners: BTreeSet<String> =
        strings(&ticket.metadata, FILERS_KEY).into_iter().collect();
    if reopeners.is_empty() {
        reopeners.insert(ticket.created_by.clone());
    }
    reopeners.insert(UPKEEP.actor.to_owned());
    let history = tickets::history(conn, ticket.id.as_str())?;
    let reopened = history
        .iter()
        .rfind(|row| reopeners.contains(&row.actor) && is_reopen(&row.change));
    let commented = tickets::comments(conn, ticket.id.as_str())?
        .iter()
        .filter(|comment| reopened.is_none_or(|row| comment.at >= row.at))
        .any(|comment| !is_automated(&comment.author, &reopeners));
    if commented {
        return Ok(true);
    }
    Ok(history
        .iter()
        .filter(|row| reopened.is_none_or(|reopen| row.seq > reopen.seq))
        .any(|row| !is_automated(&row.actor, &reopeners) && !is_release(&row.change)))
}

/// Whether `actor` is an automated participant rather than a person.
fn is_automated(actor: &str, reopeners: &BTreeSet<String>) -> bool {
    reopeners.contains(actor)
        || actor == "ignite-dispatch"
        || actor.starts_with("cli-")
        || actor.starts_with("cloud-")
}

/// Whether a history row's change reopened a closed ticket.
fn is_reopen(change: &Value) -> bool {
    change.as_object().and_then(|fields| fields.get("status"))
        == Some(&json!([Status::Closed, Status::Open]))
}

/// Whether a history row's change only released the ticket.
fn is_release(change: &Value) -> bool {
    let Some(fields) = change.as_object() else {
        return false;
    };
    fields.get("status") == Some(&json!([Status::PendingApproval, Status::Open]))
        && fields
            .keys()
            .all(|key| matches!(key.as_str(), "status" | "updated_at" | "version"))
}

/// Acts on the verdict of a ticket nobody touched; returns whether it closed.
fn act(conn: &mut Connection, ticket: &Ticket, verdict: Verdict, now: Timestamp) -> Result<bool> {
    let id = ticket.id.to_string();
    let since = ticket
        .metadata
        .get(CLEARED_SINCE_KEY)
        .and_then(Value::as_str)
        .and_then(|at| Timestamp::parse(at).ok());
    let (reason, confirmed) = match verdict {
        Verdict::Cleared(reason) => (reason, false),
        Verdict::ConfirmedClear(reason) => (reason, true),
        Verdict::Present | Verdict::Unwatched => {
            present(conn, ticket, since.is_some(), now)?;
            return Ok(false);
        }
    };
    match ticket.status {
        Status::InProgress => {
            if !ticket.metadata.contains_key(NOTED_KEY) {
                let ops = vec![
                    Operation::Comment {
                        id: id.clone(),
                        text: format!(
                            "The fault this ticket reports has cleared: {reason} Ignite leaves \
                             a ticket in progress to its worker; close it if nothing is left \
                             to do."
                        ),
                    },
                    meta(
                        &id,
                        BTreeMap::from([(NOTED_KEY, json!(now.to_string()))]),
                        &[],
                    ),
                ];
                apply(conn, ticket, ops, now)?;
            }
            Ok(false)
        }
        Status::Open | Status::PendingApproval if holds_saved_landing(ticket) => {
            retain(conn, ticket, &reason, now)?;
            Ok(false)
        }
        Status::Open | Status::PendingApproval => {
            if !confirmed && !settling(ticket, now) {
                let returned = ticket
                    .metadata
                    .get(RETURNS_KEY)
                    .and_then(Value::as_u64)
                    .is_some_and(|returns| returns > 0);
                let hold = if returned {
                    RETURNED_HOLD_SECONDS
                } else {
                    HOLD_SECONDS
                };
                let Some(since) = since else {
                    let mut set = BTreeMap::from([(CLEARED_SINCE_KEY, json!(now.to_string()))]);
                    // A ticket filed to wait before any worker claims it (a cause of incomplete
                    // checks that may go away by itself) keeps waiting until it closes, so no
                    // worker starts on a fault already seen to have cleared, even when its first
                    // wait has already run out.
                    let claimable = now.plus_seconds(hold + CLOSE_MARGIN_SECONDS);
                    let extend = match ticket.defer_until {
                        Some(until) if until < claimable => Some(Some(until)),
                        None if ticket.metadata.contains_key(SETTLE_UNTIL_KEY) => Some(None),
                        _ => None,
                    };
                    if let Some(previous) = extend {
                        let before = previous
                            .filter(|until| *until > now)
                            .map(|until| until.to_string());
                        set.insert(CLEAR_DEFERRED_KEY, json!(before));
                    }
                    let mut ops = vec![meta(&id, set, &[])];
                    if extend.is_some() {
                        ops.push(defer(&id, Some(claimable)));
                    }
                    apply(conn, ticket, ops, now)?;
                    return Ok(false);
                };
                if now.seconds_since(since) < hold {
                    return Ok(false);
                }
            }
            let set = BTreeMap::from([
                (AUTO_CLOSED_KEY, json!(now.to_string())),
                (STATUS_BEFORE_KEY, json!(ticket.status)),
            ]);
            let ops = vec![
                meta(
                    &id,
                    set,
                    &[CLEARED_SINCE_KEY, NOTED_KEY, CLEAR_DEFERRED_KEY],
                ),
                Operation::Close {
                    id: id.clone(),
                    reason: format!("{CLOSE_PREFIX} its fault cleared: {reason}"),
                    include_ready: false,
                },
            ];
            apply(conn, ticket, ops, now)
        }
        // A deferred or blocked ticket was put there by someone, who decides.
        _ => Ok(false),
    }
}

/// Whether the ticket holds work that a worker saved to a branch, judged ready to land, and gave
/// back only because the landing was refused (see `is_landing_retry`). A release that saved no
/// changed files is an empty hand-off, and a landing clears both keys, so neither counts.
fn holds_saved_landing(ticket: &Ticket) -> bool {
    is_landing_retry(ticket)
        && ticket
            .metadata
            .get(SAVED_FILES)
            .and_then(Value::as_array)
            .is_some_and(|files| !files.is_empty())
}

/// Keeps open a ticket whose fault cleared while it holds a saved landing. It is told once
/// ([`NOTED_KEY`]), and any clear spell an earlier pass started ends as [`present`] ends one, so
/// the ticket is never deferred to the end of a hold that will not close it. A later pass with
/// nothing left to change applies nothing.
fn retain(conn: &mut Connection, ticket: &Ticket, reason: &str, now: Timestamp) -> Result<()> {
    let id = ticket.id.to_string();
    let mut set = BTreeMap::new();
    let mut ops = Vec::new();
    if !ticket.metadata.contains_key(NOTED_KEY) {
        let branch = ticket
            .metadata
            .get(SAVED_BRANCH)
            .and_then(Value::as_str)
            .unwrap_or("its saved branch");
        ops.push(Operation::Comment {
            id: id.clone(),
            text: format!(
                "The fault this ticket reports has cleared: {reason} Ignite keeps the ticket \
                 open because `{branch}` holds work that was ready to land when its landing was \
                 refused. The next worker lands it, or closes the ticket if a later change \
                 already replaced it."
            ),
        });
        set.insert(NOTED_KEY, json!(now.to_string()));
    }
    let unset: Vec<&str> = [CLEARED_SINCE_KEY, CLEAR_DEFERRED_KEY]
        .into_iter()
        .filter(|key| ticket.metadata.contains_key(*key))
        .collect();
    if ops.is_empty() && unset.is_empty() {
        return Ok(());
    }
    ops.push(meta(&id, set, &unset));
    if let Some(before) = ticket.metadata.get(CLEAR_DEFERRED_KEY) {
        let before = before
            .as_str()
            .and_then(|at| Timestamp::parse(at).ok())
            .filter(|until| *until > now);
        ops.push(defer(&id, before));
    }
    apply(conn, ticket, ops, now)?;
    Ok(())
}

/// Whether a ticket is still in its settle window ([`filing::SETTLE_SECONDS`] after filing). A
/// ticket in it that no worker has claimed closes as soon as its fault clears: the window exists
/// so that upkeep can close tickets for faults that end by themselves before anyone works on them.
fn settling(ticket: &Ticket, now: Timestamp) -> bool {
    ticket
        .metadata
        .get(SETTLE_UNTIL_KEY)
        .and_then(Value::as_str)
        .and_then(|at| Timestamp::parse(at).ok())
        .is_some_and(|until| now < until)
}

/// Ends the clear spell of a ticket whose fault is present again. The fault is back, so the wait
/// added for its clear ends too: the ticket keeps only the wait it was filed with, if that has
/// not run out.
fn present(conn: &mut Connection, ticket: &Ticket, clearing: bool, now: Timestamp) -> Result<()> {
    let id = ticket.id.to_string();
    let deferred = ticket.metadata.get(CLEAR_DEFERRED_KEY);
    if !clearing && deferred.is_none() {
        return Ok(());
    }
    let mut ops = vec![meta(
        &id,
        BTreeMap::new(),
        &[CLEARED_SINCE_KEY, CLEAR_DEFERRED_KEY],
    )];
    if let Some(before) = deferred {
        let before = before
            .as_str()
            .and_then(|at| Timestamp::parse(at).ok())
            .filter(|until| *until > now);
        ops.push(defer(&id, before));
    }
    apply(conn, ticket, ops, now)?;
    Ok(())
}

/// An update that sets only the ticket's `defer_until`.
fn defer(id: &str, until: Option<Timestamp>) -> Operation {
    Operation::Update {
        id: id.to_owned(),
        set: Some(TicketFields {
            defer_until: Some(until),
            ..TicketFields::default()
        }),
        add_labels: Vec::new(),
        remove_labels: Vec::new(),
        set_meta: BTreeMap::new(),
        unset_meta: Vec::new(),
    }
}

/// An update that only sets and unsets metadata.
pub(crate) fn meta(id: &str, set: BTreeMap<&str, Value>, unset: &[&str]) -> Operation {
    Operation::Update {
        id: id.to_owned(),
        set: None,
        add_labels: Vec::new(),
        remove_labels: Vec::new(),
        set_meta: set
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
        unset_meta: unset.iter().map(|key| (*key).to_owned()).collect(),
    }
}

/// Applies `ops` if the ticket has not changed since it was read; returns whether they applied.
/// A ticket that changed is looked at again on the next pass.
pub(super) fn apply(
    conn: &mut Connection,
    ticket: &Ticket,
    ops: Vec<Operation>,
    now: Timestamp,
) -> Result<bool> {
    let mut tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let applied = apply_in(&mut tx, ticket, ops, now)?;
    if applied {
        tx.commit()?;
    }
    Ok(applied)
}

/// [`apply`] inside a transaction the caller started and commits.
pub(super) fn apply_in(
    tx: &mut Transaction<'_>,
    ticket: &Ticket,
    ops: Vec<Operation>,
    now: Timestamp,
) -> Result<bool> {
    let request = BatchRequest {
        preconditions: vec![Precondition::Version {
            id: ticket.id.clone(),
            version: ticket.version,
        }],
        ops,
    };
    Ok(matches!(
        batch::apply_in(tx, &request, UPKEEP.actor, UPKEEP.machine, now)?,
        BatchOutcome::Applied(_)
    ))
}

/// Gives each open ticket filed before tickets recorded their fault the fault its signature
/// stands for, when upkeep can rebuild that signature, and an empty category otherwise, which
/// is never watched.
fn backfill(conn: &mut Connection, now: Timestamp) -> Result<()> {
    let mut select = conn.prepare(
        "SELECT id, json_extract(metadata, '$.ignite_signature') FROM tickets
         WHERE status != 'closed' AND json_extract(metadata, '$.ignite_signature') IS NOT NULL
           AND json_extract(metadata, '$.ignite_fault') IS NULL",
    )?;
    let missing = select
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    drop(select);
    if missing.is_empty() {
        return Ok(());
    }
    let mut known: BTreeMap<String, Signature> = BTreeMap::new();
    let mut add = |signature: Signature| {
        known.insert(signature.key(), signature);
    };
    let ids = {
        let mut select = conn.prepare("SELECT id FROM tickets")?;
        select
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?
    };
    for id in &ids {
        add(Signature::of_subject(id, "stuck-epic"));
        add(Signature::of_subject(id, "held"));
    }
    let mut systems: BTreeSet<String> = ["macos", "windows"].map(str::to_owned).into();
    for machine in fleet::machines(conn)? {
        add(Signature::of_subject(&machine.id, "unreachable"));
        systems.insert(machine.os);
    }
    for os in systems {
        add(Signature::of_subject(&format!("os:{os}"), "unreachable"));
    }
    add(Signature::of_subject(
        justiciar::MASTER_LAG_SUBJECT,
        justiciar::LABEL,
    ));
    add(Signature::of_subject(
        rounds_route::SUBJECT,
        rounds_route::CATEGORY,
    ));
    for (id, key) in missing {
        let fault = known
            .get(&key)
            .map_or_else(|| json!({ "category": "" }), filing::fault_value);
        let op = meta(&id, BTreeMap::from([(FAULT_KEY, fault)]), &[]);
        let request = BatchRequest {
            preconditions: Vec::new(),
            ops: vec![op],
        };
        batch::apply(conn, &request, UPKEEP.actor, UPKEEP.machine, now)?;
    }
    Ok(())
}
