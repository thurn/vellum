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
//! - A failing check that is already switched off (by hand with `ignite flaky off`, or by a
//!   candidate) gets a train switch-off record too, and its switch is left as it is. Without the
//!   record, the next generation listed it again and failed it again: on release train 5 a
//!   client test that was already off held a generation until the incident commander switched it
//!   back on so that upkeep could switch it off for the train.
//! - A check that fails again in a later generation after this train switched it off is an
//!   Ignite fault: the verifier listed a check the hub told it to leave out, so every new
//!   generation fails it again. Release train 4 (December 16) recut its head three times this
//!   way, and each generation failed the same 20 switched-off checks, for 2 hours 25 minutes
//!   before anyone looked. Upkeep now escalates the train the first time it happens.
//!
//! Past the train's deadline (`[train] deadline_minutes` from the cut, see the store's
//! `train::deadline`) upkeep does not wait for the repair window: it settles each failure as soon
//! as the generation has one. A check with a product catch still holds the train, and upkeep
//! files a P0 `incident` ticket naming the check, its catch record and the train's elapsed time,
//! under the same signature as the six-hour escalation, which then only comments on it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use ignite_core::config::{Os, Rules};
use ignite_core::ids::{MachineId, TicketId};
use ignite_core::protocol::hub::{CheckState, ResultKey};
use ignite_core::protocol::tickets::{BatchRequest, Operation, Status};
use ignite_core::protocol::tickets::{INCIDENT_LABEL, TicketType};
use ignite_core::shutdown::local_text;
use ignite_core::time::{Timestamp, pacific_offset_minutes};
use ignite_core::tipround::shared::Policy;
use ignite_core::tipround::shared::train::{Phase, Record, Settings};
use ignite_store::hub::batch::{self, BatchOutcome};
use ignite_store::hub::check_state::{self, Switch};
use ignite_store::hub::train::deadline;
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
/// ended, or that has failed past the train's deadline, start a new generation once no failure
/// at the head is still switched on, and return the escalation it filed, if any.
pub(super) fn settle(conn: &mut Connection, rules: &Rules, now: Timestamp) -> Result<Vec<Filed>> {
    let Some(settings) = candidate_round::policy(conn)?
        .and_then(|policy| policy.train)
        .filter(|settings| settings.switch_off_unattributed)
    else {
        return Ok(Vec::new());
    };
    if !train::status(conn)?
        .active
        .is_some_and(|record| due(&settings, &record, now))
    {
        return Ok(Vec::new());
    }
    let mut tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let Some(record) = train::status(&tx)?
        .active
        .filter(|record| due(&settings, record, now))
    else {
        return Ok(Vec::new());
    };
    let owners = train::repairs::owners(&tx, record.pin.train)?;
    let policy = candidate_round::policy(&tx)?;
    let relisted = relisted(&tx, &record)?;
    let mut recorded: BTreeSet<_> = switch_offs::checks(&tx, record.pin.train)?
        .into_iter()
        .collect();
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
                if recorded.insert(key.check.clone()) {
                    already_off(&tx, &owners, &record, key, now)?;
                }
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
            switched.push(switch_off(&tx, &record, key, owner, now)?);
        }
    }
    hold(&mut tx, &record, switched, now)?;
    // Past the deadline a platform still verifying would only add verdicts to a generation that
    // cannot ship, so the new generation starts without waiting for it to finish.
    if failing
        && !still_on
        && (record.phase == Phase::Repairing || settings.past_deadline(&record, now))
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
    let mut filed = relisted_alarm(conn, &record, &relisted, now)?;
    if held.is_empty() {
        return Ok(filed);
    }
    if settings.past_deadline(&record, now) {
        filed.extend(incident(conn, &record, &held, now)?);
    } else {
        filed.extend(escalate(conn, &record, &held, now)?);
    }
    Ok(filed)
}

/// The checks failed at the current generation that this train switched off in an earlier one.
fn relisted(conn: &Connection, record: &Record) -> Result<BTreeSet<String>> {
    let earlier: BTreeSet<String> = switch_offs::entries(conn, record.pin.train)?
        .into_iter()
        .filter(|entry| entry.pin.generation < record.pin.generation)
        .map(|entry| entry.check.to_string())
        .collect();
    let mut relisted = BTreeSet::new();
    for snapshot in train::evidence(conn, &record.pin)? {
        relisted.extend(
            snapshot
                .failed
                .iter()
                .map(|key| key.check.to_string())
                .filter(|check| earlier.contains(check)),
        );
    }
    Ok(relisted)
}

/// Switches `key`'s check off for `record`'s train, journals it, and returns what [`hold`]
/// needs to attach it to a restore ticket.
fn switch_off(
    tx: &Transaction<'_>,
    record: &Record,
    key: &ResultKey,
    owner: TicketId,
    now: Timestamp,
) -> Result<Switched> {
    let check = key.check.as_str();
    let reason = format!(
        "The repair window of release train {} ended with no landing attributed to this \
         failure, and no fix of this check has changed product behavior, so upkeep \
         switched it off and the train verifies again without it.",
        record.pin.train.0
    );
    check_state::switch(
        tx,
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
        tx,
        &SwitchOff {
            check: key.check.clone(),
            result: key.clone(),
            pin: record.pin.clone(),
            ticket: Some(owner.clone()),
            reason,
            at: now,
        },
    )?;
    Ok(Switched {
        key: key.clone(),
        family: family_of(tx, check)?,
        had_regression: orphaned_off::has_regression(tx, check)?,
        owner,
    })
}

/// Records a train switch-off for `key`, whose check is already switched off, and leaves its
/// switch as it is. The repair ticket that owns the failure, if any, owns the record.
fn already_off(
    tx: &Transaction<'_>,
    owners: &[(TicketId, Repair)],
    record: &Record,
    key: &ResultKey,
    now: Timestamp,
) -> Result<()> {
    let owner = owners
        .iter()
        .find(|(_, repair)| {
            repair.evidence.iter().any(|seen| {
                seen.result
                    .as_ref()
                    .is_some_and(|r| r.check == key.check && r.platform == key.platform)
            })
        })
        .map(|(id, _)| id.clone());
    switch_offs::record(
        tx,
        &SwitchOff {
            check: key.check.clone(),
            result: key.clone(),
            pin: record.pin.clone(),
            ticket: owner,
            reason: format!(
                "{} failed on release train {} while already switched off, so the train \
                 verifies again without it.",
                key.check, record.pin.train.0
            ),
            at: now,
        },
    )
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

/// Whether the train's failures are settled now: its repair window has ended, or it is past its
/// deadline and has a failure.
fn due(settings: &Settings, record: &Record, now: Timestamp) -> bool {
    matches!(record.phase, Phase::Verifying | Phase::Repairing)
        && record.broken_build.is_none()
        && (record.defer_at.is_some_and(|at| now >= at)
            || (record.first_failure_at.is_some() && settings.past_deadline(record, now)))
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

/// File the train's escalation past its deadline as a P0 incident: each check in `held` has
/// caught a product defect before or is protected, so it holds a train that should already
/// have shipped. The ticket names each check's catch record and the train's elapsed time. It
/// shares the six-hour escalation's signature, so that escalation comments on it instead of
/// filing a second ticket.
fn incident(
    conn: &mut Connection,
    record: &Record,
    held: &BTreeSet<String>,
    now: Timestamp,
) -> Result<Vec<Filed>> {
    let id = record.pin.train;
    let elapsed = now.seconds_since(record.started_at).max(0.0) / 60.0;
    let (hours, minutes) = (elapsed as u64 / 60, elapsed as u64 % 60);
    let mut checks = String::new();
    for check in held {
        let catches = deadline::product_catches(conn, check)?;
        let record = if catches.is_empty() {
            "no product catch on record; it is protected or a build check".to_owned()
        } else {
            format!(
                "fixes that changed product behavior: {}",
                catches.join(", ")
            )
        };
        let _ = write!(checks, "\n- `{check}`: {record}.");
    }
    let names = held.iter().cloned().collect::<Vec<_>>().join(", ");
    let mut filing = trains::alert(
        id,
        format!("{}\n{names}\ndeadline", record.started_at),
        format!(
            "Release train {} is past its deadline, held by {names}",
            id.0
        ),
        format!(
            "Release train {} was cut {hours} h {minutes} min ago and is past its deadline. Its \
             head {} fails these checks, and upkeep left each one on, because a failure of it has \
             caught a product defect before or it is protected:\n{checks}\n\nFind the cause of \
             each failure and repair it on the train, or decide that the check is wrong and \
             switch it off with `ignite flaky off`, which takes it out of the train's next \
             generation.",
            id.0, record.pin.head,
        ),
    );
    filing.fields.ticket_type = Some(TicketType::Bug);
    filing.fields.priority = Some(0);
    filing.fields.labels = Some(vec![INCIDENT_LABEL.into(), "tier:high".into()]);
    Ok(filing::file_if(conn, UPKEEP, &filing, now, |tx| {
        Ok(train::status(tx)?
            .active
            .is_some_and(|live| live.pin.train == id))
    })?
    .into_iter()
    .collect())
}

/// File the train's escalation for checks that failed at the current generation although the
/// train switched them off in an earlier one. A new generation cannot help, because the
/// verifier will list them again, so this is an Ignite fault for the justiciar to fix.
fn relisted_alarm(
    conn: &mut Connection,
    record: &Record,
    relisted: &BTreeSet<String>,
    now: Timestamp,
) -> Result<Vec<Filed>> {
    if relisted.is_empty() {
        return Ok(Vec::new());
    }
    let id = record.pin.train;
    let generation = record.pin.generation;
    let checks = relisted.iter().cloned().collect::<Vec<_>>().join(", ");
    let filing = trains::alert(
        id,
        format!(
            "{}\nrelisted at generation {generation}\n{checks}",
            record.started_at
        ),
        format!(
            "Release train {} failed checks it had already switched off",
            id.0
        ),
        format!(
            "Release train {} switched off {checks} in an earlier generation, and generation \
             {generation} at head {} listed and failed them again. The hub sends a train's \
             switch-offs with each verification lease, and the verifier must leave those checks \
             out of its listing. Since that did not happen, every new generation will fail them \
             again, so this is a fault in Ignite, not in the checks. Find why the verifier \
             listed them (its tip-round log, and the `switched_off` field of the hub's train \
             claim response), fix it, deploy the fix, and then start a new generation with \
             `ignite train recut`.",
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
