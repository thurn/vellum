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

pub(super) fn recovery(receipt: &str, hours: f64) -> String {
    format!(
        "Landing receipt {receipt} has waited {hours:.1} hours for release. The freeze pauses \
         ordinary landings while the train drains the waiting work. Recovery tickets can still \
         land, and the train can propagate fixes and reconcile staging.\n\n\
         Inspect the active train and its repair tickets. Restore any stalled verifier and \
         resolve any unowned blocker. Record each mitigation and its evidence here. Upkeep \
         ends the freeze after the receipts that were overdue when it froze ship or have \
         verified exclusions with repair owners, and the train reconciles. The postmortem uses this ticket's record."
    )
}

pub(super) fn postmortem(receipt: &str, hours: f64, context: &str) -> String {
    format!(
        "Landing receipt {receipt} waited {hours:.1} hours for release. {context}\n\n\
         Trace the receipt through collection, checking, repair, promotion and reconciliation. \
         Identify what held up delivery and what prevented earlier recovery. Fix the workflow \
         or infrastructure that allowed the stall and add a check that would catch a recurrence."
    )
}
