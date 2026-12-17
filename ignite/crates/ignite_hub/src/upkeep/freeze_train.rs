use ignite_core::ids::TicketId;
use ignite_core::protocol::tickets::Status;
use ignite_core::tipround::shared::train::BranchDisposition;
use ignite_store::Result;
use ignite_store::hub::{tickets, train};
use rusqlite::Connection;

pub(super) fn fix_tickets(conn: &Connection) -> Result<Vec<TicketId>> {
    let mut allowed = Vec::new();
    let mut dispositions = train::exclusions(conn)?;
    if let Some(record) = train::status(conn)?.active {
        allowed.extend(
            train::repairs::owners(conn, record.pin.train)?
                .into_iter()
                .map(|(id, _)| id),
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
