//! Settles the repair tickets of a release train that is about to ship or has shipped.
//!
//! A ticket whose checks all pass is closed: nothing is left to repair. Upkeep used to close
//! every other ticket as well, and that lost finished work. On December 22 a worker fixed the
//! cause of a failure on release train 27, saved the fix and waited for the train to accept
//! repairs. The train shipped first, upkeep closed the ticket, and the fix never reached
//! `staging`, so train 28 failed the same check a minute after its cut and another worker spent
//! 73 minutes on it. Such a ticket now becomes an ordinary `staging` ticket with the same ID,
//! saved branch, comments and evidence, so the pool offers it at once.

use std::collections::BTreeMap;

use ignite_core::ids::CheckName;
use ignite_core::protocol::hub::{CheckState, ResultKey};
use ignite_core::protocol::tickets::{Operation, Status, Ticket, TicketFields};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{Phase, Record};
use ignite_store::Result;
use ignite_store::hub::train::repairs::{self, Repair, Sealed};
use ignite_store::hub::{check_state, tickets, train};
use rusqlite::{Connection, Transaction, params};
use serde_json::json;

use super::freeze_holds::{HOLD_TRAIN, TrainMark};
use super::native_rescue::CLOUD_OS;
use super::regressions::passed_on_newer_landing;
use super::train_repairs::{NEEDS_FLEET, apply, close, same_check};
use crate::routes::dispatch::SAVED_BRANCH;

/// Closes the repair tickets of sealed trains whose checks are settled, and turns the others
/// into `staging` tickets once their train has shipped. A train that is still promoting can go
/// back to verifying, so its unsettled tickets wait.
pub(super) fn settle(tx: &mut Transaction<'_>, now: Timestamp) -> Result<()> {
    for Sealed {
        train,
        ticket,
        repair,
    } in repairs::sealed(tx)?
    {
        let unsettled = unsettled(tx, &train, &repair)?;
        if unsettled.is_empty() {
            close(tx, &ticket, "The release train has sealed.", now)?;
        } else if train.phase != Phase::Promoting
            && let Some(ticket) = tickets::load(tx, ticket.as_str())?
        {
            hand_to_staging(tx, &train, &ticket, repair, &unsettled, now)?;
        }
    }
    Ok(())
}

/// The checks of `repair` that nothing settled: each has no pass at the train's head or on a
/// later landing on `staging`, and is not switched off.
fn unsettled(conn: &Connection, train: &Record, repair: &Repair) -> Result<Vec<ResultKey>> {
    let mut checks: Vec<ResultKey> = Vec::new();
    for result in repair
        .evidence
        .iter()
        .filter_map(|seen| seen.result.as_ref())
    {
        if !checks.iter().any(|known| same_check(known, result)) {
            checks.push(result.clone());
        }
    }
    if checks.is_empty() {
        return Ok(checks);
    }
    let evidence = train::evidence(conn, &train.pin)?;
    let switched_off: Vec<CheckName> = train::switch_offs::checks(conn, train.pin.train)?;
    let cut = train.started_at.to_string();
    let mut unsettled = Vec::new();
    for result in checks {
        let has = |keys: &[ResultKey]| keys.iter().any(|key| same_check(key, &result));
        let passed =
            evidence.iter().any(|e| has(&e.passed)) && !evidence.iter().any(|e| has(&e.failed));
        let check = result.check.as_str();
        if passed
            || switched_off.contains(&result.check)
            || check_state::state(conn, check)? == Some(CheckState::Off)
            || passed_on_newer_landing(
                conn,
                check,
                result.platform.map_or("", |platform| platform.as_str()),
                train.pin.head.as_str(),
                &cut,
            )?
        {
            continue;
        }
        unsettled.push(result);
    }
    Ok(unsettled)
}

/// Turns `ticket` into an ordinary `staging` ticket for `unsettled`. The record of its repair
/// stays with the train, marked as handed over, and the ticket's metadata keeps the evidence.
fn hand_to_staging(
    tx: &mut Transaction<'_>,
    train: &Record,
    ticket: &Ticket,
    mut repair: Repair,
    unsettled: &[ResultKey],
    now: Timestamp,
) -> Result<()> {
    let id = ticket.id.to_string();
    let number = train.pin.train.0;
    let checks = unsettled
        .iter()
        .map(|key| match key.platform {
            Some(platform) => format!("- `{}` on {platform}", key.check),
            None => format!("- `{}`", key.check),
        })
        .collect::<Vec<_>>()
        .join("\n");
    let saved = if ticket.metadata.contains_key(SAVED_BRANCH) {
        " Start from the work saved on this ticket, which was based on the train."
    } else {
        ""
    };
    let body = format!(
        "Release train {number} failed the checks below and shipped at {} before a repair \
         landed. No later landing on staging has passed them either.\n\n{checks}\n\n\
         Repair them on staging with an ordinary landing: the train accepts no more repairs, and \
         the next train fails until the fix lands.{saved} If the checks already pass on current \
         staging, close this ticket and name the landing that fixed them.",
        train.pin.head
    );
    let comment = format!(
        "Release train {number} shipped before this repair landed, so the fix now belongs on \
         staging. This is an ordinary staging ticket from now on, with its saved work, comments \
         and evidence unchanged. Land the fix with `ignite land`."
    );
    // The hold ends with the train. A deferral that someone set since is theirs.
    let mark = ticket
        .metadata
        .get(HOLD_TRAIN)
        .and_then(|value| serde_json::from_value::<TrainMark>(value.clone()).ok());
    let waits_for_train = mark.is_some_and(|mark| ticket.defer_until == Some(mark.until));
    let mut remove_labels = vec![
        repairs::LABEL.to_owned(),
        repairs::INFRASTRUCTURE_LABEL.to_owned(),
    ];
    // Only the push to the train's ref needed a fleet machine. A cloud container can land on
    // staging, but it cannot run another platform's check.
    if unsettled
        .iter()
        .all(|key| key.platform.is_none_or(|platform| platform == CLOUD_OS))
    {
        remove_labels.push(NEEDS_FLEET.to_owned());
    }
    remove_labels.retain(|label| ticket.labels.contains(label));
    // A worker who holds the ticket is told, because the repair it prepared targets the train.
    let set_meta = if ticket.status == Status::InProgress {
        let next: i64 = tx.query_row(
            "SELECT COALESCE(MAX(n), 0) + 1 FROM comments WHERE ticket = ?1",
            params![id],
            |row| row.get(0),
        )?;
        BTreeMap::from([("tell".to_owned(), json!(next))])
    } else {
        BTreeMap::new()
    };
    let ops = vec![
        Operation::Comment {
            id: id.clone(),
            text: comment,
        },
        Operation::Update {
            id,
            set: Some(TicketFields {
                title: Some(format!(
                    "Repair on staging what release train {number} shipped with"
                )),
                body: Some(body),
                priority: Some(0),
                defer_until: waits_for_train.then_some(None),
                ..TicketFields::default()
            }),
            set_meta,
            unset_meta: vec![HOLD_TRAIN.to_owned()],
            add_labels: Vec::new(),
            remove_labels,
        },
    ];
    apply(tx, ops, now)?;
    repair.staging_since = Some(now);
    repairs::save(tx, train.pin.train, &ticket.id, &repair)
}

#[cfg(test)]
#[path = "train_shipped_tests.rs"]
mod tests;
