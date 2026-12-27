//! Collection can stall before there is a train record. Use the same
//! signature through a late cut, verification, promotion and reconciliation.

use ignite_core::protocol::tickets::{JUSTICIAR_LABEL, Status, Ticket, TicketFields, TicketType};
use ignite_core::shutdown::local_text;
use ignite_core::time::{Timestamp, pacific_offset_minutes};
use ignite_core::tipround::shared::train::{BranchDisposition, Phase, TrainId};
use ignite_store::Result;
use ignite_store::hub::{
    candidate_round, incidents::STALE, tickets, train, train::safety::WaitingCut,
};
use rusqlite::Connection;

use crate::upkeep::clearing_kinds::Verdict;
use crate::upkeep::filing::{self, Filed, Filing, UPKEEP};
use crate::upkeep::freeze;
use crate::upkeep::signature::Signature;

pub(crate) const CATEGORY: &str = "release-train-stall";

pub(in crate::upkeep) fn signature(id: TrainId) -> Signature {
    Signature::of_subject(&id.0.to_string(), CATEGORY)
}

pub(in crate::upkeep) fn alert(
    id: TrainId,
    evidence: String,
    title: String,
    body: String,
) -> Filing {
    Filing {
        signature: signature(id),
        evidence,
        fields: TicketFields {
            title: Some(title),
            body: Some(body),
            priority: Some(0),
            ticket_type: Some(TicketType::Bug),
            labels: Some(vec![JUSTICIAR_LABEL.into(), "tier:high".into()]),
            ..TicketFields::default()
        },
        deps: Vec::new(),
        released: true,
        person: false,
        any_machine: false,
    }
}

fn missed(conn: &Connection, now: Timestamp) -> Result<Option<WaitingCut>> {
    let Some(settings) = candidate_round::policy(conn)?.and_then(|p| p.train) else {
        return Ok(None);
    };
    // Give canonical hosts one stale-work interval to poll after a slot
    // becomes available. An active train has its own persisted deadline.
    Ok(train::safety::waiting_cut(conn, settings.interval_hours)?
        .filter(|cut| now.seconds_since(cut.available_at) >= STALE))
}

pub(super) fn lagging(conn: &Connection, now: Timestamp) -> Result<bool> {
    if let Some(record) = train::status(conn)?.active {
        return Ok(now >= record.escalate_at
            || filing::open_ticket(conn, &signature(record.pin.train))?.is_some());
    }
    Ok(missed(conn, now)?.is_some())
}

pub(super) fn missed_cut(conn: &mut Connection, now: Timestamp) -> Result<Vec<Filed>> {
    let Some(cut) = missed(conn, now)? else {
        return Ok(Vec::new());
    };
    let id = cut.train.0;
    let slot = local_text(cut.boundary, pacific_offset_minutes(cut.boundary));
    let filing = alert(
        cut.train,
        format!("{}\nMissed cut at {slot} Pacific", cut.receipt),
        format!("Release train {id} missed its scheduled cut"),
        format!(
            "Landing receipt {} was eligible at {slot} Pacific. No train started. \
                 Inspect the canonical verifier polls and the staging history after master. \
                 Restore scheduling and check that the train ships and reconciles.",
            cut.receipt,
        ),
    );
    Ok(filing::file_if(conn, UPKEEP, &filing, now, |tx| {
        Ok(missed(tx, now)?
            .is_some_and(|live| live.train == cut.train && live.receipt == cut.receipt)
            && !freeze::covers_master_lag(tx, now)?)
    })?
    .into_iter()
    .collect())
}

/// Whether an open ticket or a freeze can end the train's delay. A repair counts only once the
/// hub accepts it. Release train 52's repair was open from 8:40 PM on December 26, 2026, while
/// `repair_after_verdicts` held it until the generation had every verdict. It hid the escalation
/// due at 2:00 AM Pacific, and nobody looked at why verification was not ending until an operator
/// did at 6:00 AM.
fn owned(conn: &Connection, train: TrainId, now: Timestamp) -> Result<bool> {
    if freeze::covers_master_lag(conn, now)? {
        return Ok(true);
    }
    for (id, _) in train::repairs::owners(conn, train)? {
        if train::settled::awaiting(conn, &id, now)?.is_some_and(|train| !train.repairable) {
            continue;
        }
        if tickets::load(conn, id.as_str())?.is_some_and(|ticket| ticket.status != Status::Closed) {
            return Ok(true);
        }
    }
    for decision in train::dispositions(conn, train)? {
        if let BranchDisposition::Adaptation(id) = decision.staging
            && tickets::load(conn, id.as_str())?
                .is_some_and(|ticket| ticket.status != Status::Closed)
        {
            return Ok(true);
        }
    }
    for owed in train::record(conn, train)?.into_iter().flat_map(|r| r.owed) {
        if owed.is_open()
            && tickets::load(conn, owed.ticket.as_str())?
                .is_some_and(|ticket| ticket.status != Status::Closed)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// File the six-hour escalation of the active train, unless a freeze, an open staging adaptation
/// or an open repair that the hub accepts owns it.
///
/// This alert was right when it fired on release train 3 (December 16). Train 3's repair
/// ticket had been closed, and every macOS round left 12,527 `XMage` oracle checks without a
/// verdict because the `XMage` harness did not compile at the train's head. A missing verdict is
/// not a failure, so nothing else filed a ticket for it. The justiciar on the escalation found
/// the cause, reopened the repair ticket and landed two Ignite fixes. Its close reason said
/// "nothing remains to land" only because those landings were already recorded on the ticket.
/// The escalations that did duplicate a repair ticket came from `super::train_unattributed`,
/// which now comments on the repair ticket instead.
pub(in crate::upkeep) fn escalate_train(
    conn: &mut Connection,
    now: Timestamp,
) -> Result<Option<Filed>> {
    let Some(record) = train::status(conn)?
        .active
        .filter(|record| now >= record.escalate_at)
    else {
        return Ok(None);
    };
    if owned(conn, record.pin.train, now)? {
        return Ok(None);
    }
    let id = record.pin.train.0;
    let blocker = record
        .blocked
        .as_deref()
        .map_or_else(String::new, |reason| {
            format!("\n\nThe hub reported this blocker. {reason}")
        });
    let filing = alert(
        record.pin.train,
        record.started_at.to_string(),
        format!("Release train {id} has been active for six hours"),
        format!(
            "Release train {id} has been active for six hours without finishing. The head \
                 was {} when upkeep filed this ticket. Inspect the current phase and its \
                 verifier and repair owners. Resolve an unowned blocker, or restore an abandoned \
                 operation using its saved intent and remote observation. If it is still \
                 verifying, compare its required and deferred counts in `ignite train show` \
                 with `[train] verify_minutes`.{blocker}",
            record.pin.head,
        ),
    );
    filing::file_if(conn, UPKEEP, &filing, now, |tx| {
        Ok(train::status(tx)?
            .active
            .is_some_and(|r| r.pin.train == record.pin.train)
            && !owned(tx, record.pin.train, now)?)
    })
}

pub(super) fn ticket_train(ticket: &Ticket) -> Option<TrainId> {
    let fault = ticket.metadata.get(filing::FAULT_KEY)?;
    if fault.get("category")? != CATEGORY {
        return None;
    }
    fault.get("subject")?.as_str()?.parse().ok().map(TrainId)
}

pub(super) fn pending(conn: &Connection, id: TrainId) -> Result<Option<String>> {
    if let Some(record) = train::record(conn, id)? {
        return Ok((record.phase != Phase::Complete).then(|| record.cut.to_string()));
    }
    // Before a cut exists there is no train membership to inspect.
    if !candidate_round::train_enabled(conn)? {
        return Ok(None);
    }
    Ok(train::safety::oldest(conn, false)?.map(|receipt| receipt.commit.to_string()))
}

/// Whether dispatch leaves the train's stall ticket alone at `now`. It waits until the earlier
/// of six hours after the cut (`record.escalate_at`) and the train's `[train] deadline_minutes`.
/// A stall ticket filed before the six-hour mark, such as `train_unattributed`'s alarm for a
/// check the train switched off that failed again, would otherwise wait for that mark: release
/// train 6 (December 17) filed a deadline ticket 2 h 30 min after the cut, and dispatch never
/// offered it to any worker before the train shipped two hours later.
pub(super) fn parked(conn: &Connection, id: TrainId, now: Timestamp) -> Result<bool> {
    if let Some(record) = train::record(conn, id)? {
        let past_deadline = candidate_round::policy(conn)?
            .and_then(|policy| policy.train)
            .is_some_and(|settings| settings.past_deadline(&record, now));
        return Ok(record.phase == Phase::Complete
            || (now < record.escalate_at && !past_deadline)
            || owned(conn, id, now)?);
    }
    Ok(freeze::covers_master_lag(conn, now)?
        || missed(conn, now)?.is_none_or(|cut| cut.train != id))
}

pub(in crate::upkeep) fn verdict(conn: &Connection, ticket: &Ticket) -> Result<Verdict> {
    let Some(id) = ticket_train(ticket) else {
        return Ok(Verdict::Unwatched);
    };
    if pending(conn, id)?.is_some() {
        return Ok(Verdict::Present);
    }
    Ok(Verdict::ConfirmedClear(format!(
        "Release train {} no longer has an outstanding cut.",
        id.0
    )))
}
