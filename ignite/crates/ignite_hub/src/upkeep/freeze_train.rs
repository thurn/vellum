use ignite_core::config::Rules;
use ignite_core::ids::TicketId;
use ignite_core::protocol::tickets::{JUSTICIAR_LABEL, Status, TicketFields, TicketType};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{BranchDisposition, OwedAdaptation, TrainId};
use ignite_store::Result;
use ignite_store::hub::{tickets, train, train::safety::ExcludedReceipt};
use rusqlite::Connection;

use super::super::clearing_kinds::Verdict;
use super::super::filing::{self, Filed, Filing, UPKEEP};
use super::super::signature::Signature;

/// The fault category of the P0 justiciar ticket filed when an excluded receipt reaches
/// `[rules] freeze_after_hours` while release trains are on schedule.
pub(crate) const EXCLUDED_RECEIPT_CATEGORY: &str = "train-excluded-receipt";

/// Whether release trains are late enough to freeze landings, or only an excluded receipt is
/// overdue.
pub(super) enum TrainLateness {
    Late {
        landing: String,
        since: Timestamp,
        waited: f64,
        active_train: Option<TrainId>,
    },
    ExcludedOnly {
        receipt: ExcludedReceipt,
        waited: f64,
    },
    OnTime,
}

/// Evaluates train lateness against `[rules] freeze_after_hours`.
///
/// A train-mode freeze triggers only on train lateness itself: an unexcluded waiting receipt
/// that has waited `freeze_after_hours` (missing two scheduled six-hour trains), or an active
/// train that has been running for `freeze_after_hours` without completing. A receipt that is
/// old only because a promoted train excluded it (for example when its owner closed before
/// promotion) returns [`TrainLateness::ExcludedOnly`] so upkeep files a P0 justiciar ticket
/// without freezing landings.
pub(super) fn lateness(conn: &Connection, rules: &Rules, now: Timestamp) -> Result<TrainLateness> {
    let threshold = rules.freeze_after_seconds();
    if let Some(receipt) = train::safety::oldest_unexcluded(conn)? {
        let waited = now.seconds_since(receipt.accepted_at);
        if waited >= threshold {
            return Ok(TrainLateness::Late {
                landing: receipt.commit.to_string(),
                since: receipt.accepted_at,
                waited,
                active_train: None,
            });
        }
    }
    if let Some(record) = train::status(conn)?.active {
        let waited = now.seconds_since(record.started_at);
        if waited >= threshold {
            return Ok(TrainLateness::Late {
                landing: record.cut.to_string(),
                since: record.started_at,
                waited,
                active_train: Some(record.pin.train),
            });
        }
    }
    if let Some(receipt) = train::safety::oldest_excluded(conn)? {
        let waited = now.seconds_since(receipt.landing.accepted_at);
        if waited >= threshold {
            return Ok(TrainLateness::ExcludedOnly { receipt, waited });
        }
    }
    Ok(TrainLateness::OnTime)
}

/// Files a P0 justiciar ticket for an excluded receipt that has waited `freeze_after_hours`
/// without freezing landings.
pub(super) fn file_excluded_receipt(
    conn: &mut Connection,
    receipt: &ExcludedReceipt,
    waited: f64,
    now: Timestamp,
) -> Result<Filed> {
    let commit = receipt.landing.commit.as_str();
    let train_id = receipt.train.0;
    let owner = receipt.owner.as_str();
    let hours = waited / 3600.0;
    let reason = if receipt.owner_closed {
        format!(
            "Its owner ticket {owner} closed before release train {train_id} promoted, so \
             confirmed exclusion rejected it and the receipt stayed pending."
        )
    } else {
        format!(
            "Its exclusion under owner ticket {owner} on release train {train_id} was not \
             confirmed at promotion, so the receipt stayed pending."
        )
    };
    let filing = Filing {
        signature: Signature::of_subject(commit, EXCLUDED_RECEIPT_CATEGORY),
        evidence: format!("{commit}\ntrain {train_id}\nowner {owner}"),
        fields: TicketFields {
            title: Some(format!("Excluded release receipt waited {hours:.0} hours")),
            body: Some(format!(
                "Landing receipt {commit} has waited {hours:.1} hours for release after release \
                 train {train_id} excluded it. {reason}\n\n\
                 Landings were not frozen because release trains are not behind schedule; \
                 pausing unrelated landings does not resolve an excluded receipt.\n\n\
                 Inspect the exclusion and its owner ticket {owner}. Reopen the repair owner or \
                 nominate a verified replacement so the next train clears the receipt. Read \
                 `ignite guide justiciar` before anything else."
            )),
            ticket_type: Some(TicketType::Task),
            priority: Some(0),
            labels: Some(vec![JUSTICIAR_LABEL.to_owned(), "tier:high".to_owned()]),
            ..TicketFields::default()
        },
        deps: Vec::new(),
        released: true,
        person: false,
        any_machine: false,
    };
    filing::file(conn, UPKEEP, &filing, now)
}

pub(crate) fn excluded_receipt_verdict(conn: &Connection, commit: &str) -> Result<Verdict> {
    if train::safety::is_pending(conn, commit)? {
        Ok(Verdict::Present)
    } else {
        Ok(Verdict::Cleared(
            "the excluded receipt is no longer pending release.".to_owned(),
        ))
    }
}

pub(super) fn fix_tickets(conn: &Connection) -> Result<Vec<TicketId>> {
    let mut allowed = Vec::new();
    let mut dispositions = train::exclusions(conn)?;
    if let Some(record) = train::status(conn)?.active {
        allowed.extend(
            train::repairs::owners(conn, record.pin.train)?
                .into_iter()
                .map(|(id, _)| id),
        );
        // An earlier train owns the disposition, but this train cannot promote until
        // the adaptation lands on staging and the verifier applies it.
        allowed.extend(
            record
                .owed
                .into_iter()
                .filter(OwedAdaptation::is_open)
                .map(|owed| owed.ticket),
        );
        dispositions.extend(train::dispositions(conn, record.pin.train)?);
    }
    for decision in dispositions {
        if let BranchDisposition::Adaptation(ticket) = decision.staging {
            allowed.push(ticket);
        }
        allowed.push(decision.owner);
    }
    let mut open = Vec::new();
    for id in allowed {
        if tickets::load(conn, id.as_str())?.is_some_and(|ticket| ticket.status != Status::Closed) {
            open.push(id);
        }
    }
    Ok(open)
}

pub(crate) fn recovery(receipt: &str, hours: f64) -> String {
    format!(
        "Landing receipt {receipt} has waited {hours:.1} hours for release. The freeze pauses \
         ordinary landings while the train drains the waiting work. Recovery tickets and changes \
         to Ignite's own source can still land, and the train can propagate fixes and reconcile \
         staging.\n\n\
         {RESPONSIBILITY}\n\n\
         Inspect the active train and its repair tickets. Restore any stalled verifier and \
         resolve any unowned blocker. Release to look again later only after recording here, \
         with numbers, why the delay is not an Ignite defect: the train's required and deferred \
         counts against `[train] verify_minutes`, and the current generation's run time against \
         that budget. Record each mitigation and its evidence here. Upkeep ends the freeze after \
         the receipts that were overdue when it froze \
         ship or have verified exclusions with repair owners, and the train \
         reconciles. The postmortem uses this ticket's record. Read `ignite guide justiciar` \
         before anything else."
    )
}

/// The paragraph of both freeze bodies that makes the justiciar answerable for the outcome.
///
/// On 2026-12-17 five justiciar passes over a train's freeze each checked only for a stalled
/// verifier and an unowned blocker, found neither, and held the ticket to look again later. The
/// train was ignoring its `verify_minutes` budget, and a fix for that waited the whole time
/// behind the freeze.
pub(super) const RESPONSIBILITY: &str = "You are responsible for getting `master` moving again, \
     and a release train back within its configured budget, by the fastest safe means. Finding \
     no stalled verifier and no unowned blocker does not end the job. Ignite acting against its \
     own configuration or published targets is a fault to fix like a crash: a train that defers \
     no checks while `verify_minutes` is above zero, a generation whose required count grows \
     from round to round, or a generation that runs several times its budget. Run `ignite \
     ticket search` for open tickets about the symptom (the train number, \"train\", the failing \
     behavior). Each landing this freeze refuses is posted as a comment on this ticket. A fix \
     that is ready lands now: holding this ticket, allow it with `ignite emergency allow \
     <ticket>` (no adoption needed), or land it yourself.";

pub(super) fn postmortem(receipt: &str, hours: f64, context: &str) -> String {
    format!(
        "Landing receipt {receipt} waited {hours:.1} hours for release. {context}\n\n\
         Trace the receipt through collection, checking, repair, promotion and reconciliation. \
         Identify what held up delivery and what prevented earlier recovery. Fix the workflow \
         or infrastructure that allowed the stall and add a check that would catch a recurrence."
    )
}
