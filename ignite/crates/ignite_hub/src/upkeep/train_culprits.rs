//! The landings that broke the checks of a repair ticket which holds all of a generation's
//! failures: how the ticket names them, and what is left of it once the train excludes one.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::hub::ResultKey;
use ignite_core::protocol::tickets::Status;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::Record;
use ignite_store::Result;
use ignite_store::hub::{
    tickets,
    train::repairs::{self, Cause, Repair, Sighting},
};
use rusqlite::Transaction;

use super::train_provisional;
use super::train_repairs::{close, same_check, save_ticket};

/// The landings that broke some of the checks of a ticket that holds all of a train's failures.
pub(super) fn note(repair: &Repair) -> String {
    if repair.cause != Cause::Unattributed {
        return String::new();
    }
    let mut broken: BTreeMap<(&Commit, Option<&TicketId>), BTreeSet<&str>> = BTreeMap::new();
    for seen in &repair.evidence {
        if let (Some(culprit), Some(result), Some(report)) =
            (seen.culprit(), &seen.result, &seen.attribution)
        {
            broken
                .entry((culprit, report.caused_by.as_ref()))
                .or_default()
                .insert(result.check.as_str());
        }
    }
    let mut note = String::new();
    for ((culprit, ticket), checks) in broken {
        if note.is_empty() {
            note.push_str("\n\nThe search for culprits confirmed these landings:\n");
        }
        let ticket = ticket.map_or("", TicketId::as_str);
        let checks = checks.into_iter().collect::<Vec<_>>().join(", ");
        let _ = write!(note, "\n- {culprit} of {ticket} broke {checks}");
    }
    note
}

/// Takes the failures of a landing that the train excluded off the repair ticket `owner`, whose
/// other failures still hold the train. The ticket closes when it has no others.
pub(super) fn landing_excluded(
    tx: &mut Transaction<'_>,
    train: &Record,
    owner: &TicketId,
    receipt: &Commit,
    now: Timestamp,
) -> Result<()> {
    const REASON: &str = "The train excluded this work. The staging repair now owns it.";
    let Some((_, mut repair)) = repairs::owners(tx, train.pin.train)?
        .into_iter()
        .find(|(id, _)| id == owner)
    else {
        return Ok(());
    };
    if repair.cause != Cause::Unattributed {
        return close(tx, owner, REASON, now);
    }
    let gone: Vec<ResultKey> = repair
        .evidence
        .iter()
        .filter(|seen| seen.culprit() == Some(receipt))
        .filter_map(|seen| seen.result.clone())
        .collect();
    let remaining: Vec<Sighting> = repair
        .evidence
        .iter()
        .filter(|seen| {
            seen.result
                .as_ref()
                .is_none_or(|key| !gone.iter().any(|g| same_check(g, key)))
        })
        .cloned()
        .collect();
    if remaining.is_empty() {
        // The closed ticket keeps its evidence, as the record of what it owned.
        return close(tx, owner, REASON, now);
    }
    if gone.is_empty() {
        return Ok(());
    }
    repair.evidence = remaining;
    let Some(ticket) = tickets::load(tx, owner.as_str())? else {
        return Ok(());
    };
    if ticket.status == Status::Closed {
        return repairs::save(tx, train.pin.train, owner, &repair);
    }
    save_ticket(tx, train, &repair, Some(&ticket), now)?;
    let names: BTreeSet<_> = gone.iter().map(|key| format!("`{}`", key.check)).collect();
    let text = format!(
        "Release train {} excluded landing {receipt}, so this ticket no longer owns the checks it \
         broke: {}. Leave their repair out. The ticket's body lists the checks that still hold \
         the train.",
        train.pin.train.0,
        names.into_iter().collect::<Vec<_>>().join(", ")
    );
    train_provisional::tell(tx, owner, text, now)
}
