//! Settles a train failure that no landing could be attributed to once the repair window ends.
//!
//! A failure attributed to a landing is deferred when the window (`[train] defer_after_minutes`)
//! ends: the landing and its dependents are undone. A failure with no attributed landing has
//! nothing to undo, so before this it held the train until someone repaired it or the train was
//! escalated after six hours. Now the candidate rule (`docs/ignite.md`, "Candidates, budgets and
//! recovery") decides it as soon as the window ends:
//!
//! - A check whose record has no product catch is switched off with the actor `train`, and the
//!   switch is written to the train's journal. A train switches a check off to ship, not because
//!   the check is worthless, so the weekly deletion batch, which collects the `candidate` actor's
//!   switch-offs, does not propose it. Instead the check is attached at once to an open restore
//!   ticket ("Restore disabled check ...", the kind orphan restoration files), whose worker
//!   repairs the test or the product and lands it, which switches it back on, or retires it.
//!   Once every failure at the head is switched off, the train starts a new generation on the
//!   same head, whose verifiers list it without those checks, so the train ships without them.
//! - A check with a product catch in its record, or one in `[rules] protected` or a build family,
//!   keeps holding the train, and upkeep escalates the train at once, as it does an unowned
//!   blocker.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use ignite_core::config::{Os, Rules};
use ignite_core::ids::{MachineId, TicketId};
use ignite_core::protocol::hub::{CheckState, ResultKey};
use ignite_core::protocol::tickets::{BatchRequest, Operation, Status};
use ignite_core::shutdown::local_text;
use ignite_core::time::{Timestamp, pacific_offset_minutes};
use ignite_core::tipround::shared::Policy;
use ignite_core::tipround::shared::train::{Phase, Record};
use ignite_store::hub::batch::{self, BatchOutcome};
use ignite_store::hub::check_state::{self, Switch};
use ignite_store::hub::train::repairs::{Cause, Repair};
use ignite_store::hub::train::switch_offs::{self, SwitchOff};
use ignite_store::hub::{candidate_round, tickets, train};
use ignite_store::{Result, StoreError};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior};

use super::filing::{self, Filed, UPKEEP};
use super::master_lag::trains;
use super::orphaned_off::{self, Candidate, Hold};
use super::unproven_holds::caught_a_defect;

/// The actor of a train's switch-off. The weekly deletion batch ignores it, and orphan
/// restoration treats the check as owned by upkeep rather than by a person, so it files a new
/// restore ticket if the first one closes with the check still off.
pub(super) const TRAIN_ACTOR: &str = "train";

/// A check switched off in this pass, with the result that failed and its repair ticket.
struct Switched {
    key: ResultKey,
    family: String,
    had_regression: bool,
    owner: TicketId,
}

/// Switch off or escalate each unattributed failure of the active train whose repair window has
/// ended, start a new generation once no failure at the head is still switched on, and return
/// the escalation it filed, if any.
pub(super) fn settle(conn: &mut Connection, rules: &Rules, now: Timestamp) -> Result<Vec<Filed>> {
    if !candidate_round::policy(conn)?
        .and_then(|policy| policy.train)
        .is_some_and(|settings| settings.switch_off_unattributed)
        || !train::status(conn)?
            .active
            .is_some_and(|record| window_over(&record, now))
    {
        return Ok(Vec::new());
    }
    let mut tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let Some(record) = train::status(&tx)?
        .active
        .filter(|record| window_over(record, now))
    else {
        return Ok(Vec::new());
    };
    let owners = train::repairs::owners(&tx, record.pin.train)?;
    let policy = candidate_round::policy(&tx)?;
    let mut held = BTreeSet::new();
    let mut failing = false;
    let mut still_on = false;
    let mut switched = Vec::new();
    for snapshot in train::evidence(&tx, &record.pin)? {
        for key in &snapshot.failed {
            failing = true;
            let check = key.check.as_str();
            let state = check_state::state(&tx, check)?;
            if state == Some(CheckState::Off) {
                continue;
            }
            let Some(owner) = unattributed_owner(&tx, &owners, key)? else {
                still_on = true;
                continue;
            };
            if state != Some(CheckState::On)
                || keeps_holding(rules, policy.as_ref(), check)
                || caught_a_defect(&tx, rules, check)?
            {
                still_on = true;
                held.insert(check.to_owned());
                continue;
            }
            let reason = format!(
                "The repair window of release train {} ended with no landing attributed to this \
                 failure, and no fix of this check has changed product behavior, so upkeep \
                 switched it off and the train verifies again without it.",
                record.pin.train.0
            );
            check_state::switch(
                &tx,
                &Switch {
                    check,
                    state: CheckState::Off,
                    actor: TRAIN_ACTOR,
                    machine: UPKEEP.machine,
                    note: &reason,
                    ticket: Some(owner.as_str()),
                    at: now,
                },
            )?;
            switch_offs::record(
                &tx,
                &SwitchOff {
                    check: key.check.clone(),
                    result: key.clone(),
                    pin: record.pin.clone(),
                    ticket: owner.clone(),
                    reason: reason.clone(),
                    at: now,
                },
            )?;
            switched.push(Switched {
                key: key.clone(),
                family: family_of(&tx, check)?,
                had_regression: orphaned_off::has_regression(&tx, check)?,
                owner,
            });
        }
    }
    hold(&mut tx, &record, switched, now)?;
    if failing
        && !still_on
        && record.phase == Phase::Repairing
        && train::unfinished(&tx, record.pin.train)?.is_none()
    {
        switch_offs::recut(
            &tx,
            &record.pin,
            &upkeep_machine()?,
            "Every failure at the head was switched off at the end of the repair window.",
            now,
        )?;
    }
    tx.commit()?;
    if held.is_empty() {
        return Ok(Vec::new());
    }
    escalate(conn, &record, &held, now)
}

/// Attach the checks switched off in this pass to restore tickets, one per family and platform,
/// and say on each repair ticket why its check is off and which ticket restores it.
fn hold(
    tx: &mut Transaction<'_>,
    record: &Record,
    switched: Vec<Switched>,
    now: Timestamp,
) -> Result<()> {
    let train = record.pin.train.0;
    let head = record.pin.head.to_string();
    let mut groups: BTreeMap<(String, Option<Os>), Vec<Switched>> = BTreeMap::new();
    for item in switched {
        groups
            .entry((item.family.clone(), item.key.platform))
            .or_default()
            .push(item);
    }
    for ((family, platform), group) in groups {
        let candidates: Vec<Candidate> = group
            .iter()
            .map(|item| Candidate {
                name: item.key.check.to_string(),
                family: family.clone(),
                platform,
                had_regression: item.had_regression,
            })
            .collect();
        let names: Vec<&str> = candidates.iter().map(|item| item.name.as_str()).collect();
        let mut why = format!(
            "Release train {train} switched these checks in `{family}` off to ship, because its \
             repair window ended with no landing attributed to their failure at head {head} and \
             no fix of them has ever changed product behavior. Switching a check off for a train \
             does not mean it is worthless: repair it or retire it.\n"
        );
        for item in &group {
            let key = &item.key;
            let on = key.platform.map_or("any platform", Os::as_str);
            let _ = write!(
                why,
                "\n- `{}` failed on {on} with input hash `{}` (repair ticket {}).",
                key.check, key.hash, item.owner
            );
        }
        let owners: BTreeSet<&TicketId> = group.iter().map(|item| &item.owner).collect();
        for owner in &owners {
            let notes = tickets::load(tx, owner.as_str())?
                .map(|ticket| ticket.notes.trim().to_owned())
                .unwrap_or_default();
            if !notes.is_empty() {
                let _ = write!(
                    why,
                    "\n\nThe diagnosis recorded on repair ticket {owner}:\n\n{notes}"
                );
            }
        }
        let attached = format!(
            "Release train {train} switched off {} to ship, with no landing attributed to the \
             failure at head {head}. This ticket now restores it too.\n\n{why}",
            names.join(", ")
        );
        let (restore, _) = orphaned_off::assign_group(
            tx,
            &Hold {
                family: &family,
                platform,
                group: &candidates,
                first_bad: &head,
                why,
                attached,
            },
            now,
        )?;
        for item in &group {
            let reason = format!(
                "{}: the repair window of release train {train} ended with no landing attributed \
                 to this failure, and no fix of this check has changed product behavior, so \
                 upkeep switched it off and the train verifies again without it. Ticket \
                 {restore} holds it until it is repaired or retired.",
                item.key.check
            );
            comment(tx, &item.owner, &reason, now)?;
        }
    }
    Ok(())
}

/// The family `check` is listed in, or its name's prefix when it is not listed.
fn family_of(conn: &Connection, check: &str) -> Result<String> {
    let listed: Option<String> = conn
        .query_row(
            "SELECT family FROM checks WHERE name = ?1",
            [check],
            |row| row.get(0),
        )
        .optional()?;
    Ok(listed.unwrap_or_else(|| check.split(':').next().unwrap_or_default().to_owned()))
}

fn window_over(record: &Record, now: Timestamp) -> bool {
    matches!(record.phase, Phase::Verifying | Phase::Repairing)
        && record.broken_build.is_none()
        && record.defer_at.is_some_and(|at| now >= at)
}

/// The open repair ticket that owns `key` as a failure without a confirmed landing, unless a
/// landing has since been attributed to it, which the train defers instead.
fn unattributed_owner(
    conn: &Connection,
    owners: &[(TicketId, Repair)],
    key: &ResultKey,
) -> Result<Option<TicketId>> {
    let sees = |repair: &Repair| {
        repair.evidence.iter().any(|seen| {
            seen.result
                .as_ref()
                .is_some_and(|r| r.check == key.check && r.platform == key.platform)
        })
    };
    if owners
        .iter()
        .any(|(_, repair)| matches!(repair.cause, Cause::Landing(_)) && sees(repair))
    {
        return Ok(None);
    }
    for (id, repair) in owners {
        if repair.cause == Cause::Unattributed
            && sees(repair)
            && tickets::load(conn, id.as_str())?.is_some_and(|t| t.status != Status::Closed)
        {
            return Ok(Some(id.clone()));
        }
    }
    Ok(None)
}

/// Whether `check` is protected by the rules or the published policy, or is a build check, which
/// a train reverts at once instead of waiting out the window.
fn keeps_holding(rules: &Rules, policy: Option<&Policy>, check: &str) -> bool {
    let family = check.split(':').next().unwrap_or_default();
    rules.is_protected(check)
        || policy.is_some_and(|policy| {
            policy.builds.contains(family)
                || policy
                    .protected
                    .as_ref()
                    .is_some_and(|names| names.contains(family) || names.contains(check))
        })
}

fn upkeep_machine() -> Result<MachineId> {
    MachineId::new(UPKEEP.machine)
        .map_err(|error| StoreError::Invalid(format!("upkeep's machine name: {error}")))
}

fn comment(tx: &mut Transaction<'_>, ticket: &TicketId, text: &str, now: Timestamp) -> Result<()> {
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops: vec![Operation::Comment {
            id: ticket.to_string(),
            text: text.to_owned(),
        }],
    };
    match batch::apply_in(tx, &request, UPKEEP.actor, UPKEEP.machine, now)? {
        BatchOutcome::Applied(_) => Ok(()),
        BatchOutcome::Conflict(_) => Err(StoreError::Rejected(format!(
            "commenting on {ticket} conflicted"
        ))),
    }
}

/// File the train's escalation, the same ticket upkeep files for a train active for six hours,
/// naming the checks that keep holding it.
fn escalate(
    conn: &mut Connection,
    record: &Record,
    held: &BTreeSet<String>,
    now: Timestamp,
) -> Result<Vec<Filed>> {
    let id = record.pin.train;
    let ended = record.defer_at.unwrap_or(now);
    let ended = local_text(ended, pacific_offset_minutes(ended));
    let checks = held.iter().cloned().collect::<Vec<_>>().join(", ");
    let filing = trains::alert(
        id,
        format!("{}\n{checks}", record.started_at),
        format!(
            "Release train {} is held by checks with no attributed landing",
            id.0
        ),
        format!(
            "The repair window of release train {} ended at {ended} Pacific, and no landing \
             could be attributed to the failure of {checks} at head {}. Each of these checks is \
             protected or has caught a product defect before, so upkeep left it on, and it holds \
             the train. Find the cause of each failure and repair it on the train, or decide that \
             the check is wrong and switch it off with `ignite flaky off`.",
            id.0, record.pin.head,
        ),
    );
    Ok(filing::file_if(conn, UPKEEP, &filing, now, |tx| {
        Ok(train::status(tx)?
            .active
            .is_some_and(|live| live.pin.train == id))
    })?
    .into_iter()
    .collect())
}

#[cfg(test)]
#[path = "train_unattributed_tests.rs"]
mod tests;
