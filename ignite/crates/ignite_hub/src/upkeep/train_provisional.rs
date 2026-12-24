//! Which repair ticket owns a train failure, and what its worker hears when more failures join
//! it. Without `[train] repair_after_verdicts` this covers only the failures that no landing is
//! confirmed to have caused.
//!
//! The hub accepts one repair per generation. With `[train] repair_after_verdicts` it accepts
//! that repair only once every check has a verdict, so the repair has to fix every failure, and
//! a train holds one open provisional ticket. On release train 31 (December 23) a second ticket
//! was filed because the first was already claimed. Both workers repaired the whole train, and
//! the second one's repair was refused after 2 hours. Without the setting the first failure
//! starts a repair, and two check families can be worked at once.

use std::collections::{BTreeMap, BTreeSet};

use ignite_core::ids::TicketId;
use ignite_core::protocol::tell::TELL_KEY;
use ignite_core::protocol::tickets::{Operation, Status};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::Record;
use ignite_store::Result;
use ignite_store::hub::{
    tickets,
    train::repairs::{Cause, Repair, Sighting},
    train::settled,
};
use rusqlite::{Connection, Transaction};
use serde_json::json;

use super::train_repairs::apply;

/// How many checks a message to a repair's worker names. The ticket's body lists them all.
const NAMED: usize = 10;

/// How many open provisional (`Cause::Unattributed`) repair tickets the train may hold before a
/// failure has to join one of them.
fn limit(conn: &Connection, train: &Record) -> Result<usize> {
    Ok(if settled::hold(conn, train)?.is_some() {
        1
    } else {
        2
    })
}

/// The provisional owner in `owners` that `sighting` joins, or `None` when it needs a new one.
pub(super) fn owner_index(
    tx: &Transaction<'_>,
    train: &Record,
    owners: &[(TicketId, Repair)],
    sighting: &Sighting,
    matches_check: impl Fn(&Sighting) -> bool + Copy,
) -> Result<Option<usize>> {
    let mut active = Vec::new();
    let mut closed_match = None;
    for (i, (id, repair)) in owners.iter().enumerate() {
        if repair.cause != Cause::Unattributed {
            continue;
        }
        let matching = repair.evidence.iter().any(matches_check);
        match tickets::load(tx, id.as_str())? {
            Some(ticket) if ticket.status != Status::Closed => {
                // Keep one owner per failure through repairs and recuts.
                if matching {
                    return Ok(Some(i));
                }
                let claimed = ticket.status == Status::InProgress;
                active.push((ticket.created_at, ticket.id, i, claimed));
            }
            _ if matching => closed_match = closed_match.or(Some(i)),
            _ => {}
        }
    }
    active.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    // A closed owner is reopened for its check, unless that would exceed a limit of one: the
    // failure then joins the open ticket.
    let limit = limit(tx, train)?;
    if closed_match.is_some() && (limit > 1 || active.is_empty()) {
        return Ok(closed_match);
    }

    // Reuse an active provisional owner that already owns this check's family.
    let family = sighting.result.as_ref().map(|r| r.check.family());
    if let Some((_, _, i, _)) = active.iter().find(|(_, _, i, _)| {
        family.is_some_and(|fam| {
            owners[*i].1.evidence.iter().any(|seen| {
                seen.result
                    .as_ref()
                    .is_some_and(|r| r.check.family() == fam)
            })
        })
    }) {
        return Ok(Some(*i));
    }
    // Prefer an unclaimed provisional owner so an unclaimed ticket absorbs new families before
    // splitting, and overflow prefers an unclaimed owner over a claimed one.
    if let Some((_, _, i, _)) = active.iter().find(|(_, _, _, claimed)| !claimed) {
        return Ok(Some(*i));
    }
    // Every active provisional owner is already claimed: open another if under the limit,
    // otherwise overflow onto the earliest one.
    if active.len() < limit {
        Ok(None)
    } else {
        Ok(active.first().map(|(_, _, i, _)| *i))
    }
}

/// Tells the worker of each claimed provisional ticket in `owners` which checks joined it since
/// `before`, in one message however many joined.
pub(super) fn tell_joined(
    tx: &mut Transaction<'_>,
    train: &Record,
    before: &[(TicketId, Repair)],
    owners: &[(TicketId, Repair)],
    now: Timestamp,
) -> Result<()> {
    for (id, repair) in owners {
        if repair.cause != Cause::Unattributed {
            continue;
        }
        let Some((_, earlier)) = before.iter().find(|(owner, _)| owner == id) else {
            continue;
        };
        let known = checks(earlier);
        let joined: Vec<_> = checks(repair).difference(&known).cloned().collect();
        if joined.is_empty()
            || tickets::load(tx, id.as_str())?
                .is_none_or(|ticket| ticket.status != Status::InProgress)
        {
            continue;
        }
        let mut names = joined
            .iter()
            .take(NAMED)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        if joined.len() > NAMED {
            names = format!("{names} and {} more", joined.len() - NAMED);
        }
        let text = format!(
            "More checks of release train {} failed or ended without a verdict, and joined this \
             ticket: {names}. The ticket's body lists every check. The hub accepts one repair for \
             each generation of the train, so fix these in the same repair.",
            train.pin.train.0
        );
        tell(tx, id, text, now)?;
    }
    Ok(())
}

/// Comments on `id`, and sends the comment to the session that works the ticket.
pub(super) fn tell(
    tx: &mut Transaction<'_>,
    id: &TicketId,
    text: String,
    now: Timestamp,
) -> Result<()> {
    let next: i64 = tx.query_row(
        "SELECT COALESCE(MAX(n), 0) + 1 FROM comments WHERE ticket = ?1",
        [id.as_str()],
        |row| row.get(0),
    )?;
    let ops = vec![
        Operation::Comment {
            id: id.to_string(),
            text,
        },
        Operation::Update {
            id: id.to_string(),
            set: None,
            set_meta: BTreeMap::from([(TELL_KEY.to_owned(), json!(next))]),
            unset_meta: Vec::new(),
            add_labels: Vec::new(),
            remove_labels: Vec::new(),
        },
    ];
    apply(tx, ops, now)?;
    Ok(())
}

/// The checks that `repair` owns, each with its platform.
fn checks(repair: &Repair) -> BTreeSet<String> {
    repair
        .evidence
        .iter()
        .filter_map(|seen| {
            let check = &seen.result.as_ref()?.check;
            Some(format!("`{check}` on {}", seen.platform))
        })
        .collect()
}
