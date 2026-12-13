//! The ticket holder can preserve gate failures for a later worker.

use super::{
    Answer, Connection, Request, TransactionBehavior, body, canonical, conflict, done, holds, load,
    same_machine, sql_failure, store_failure,
};
use ignite_core::protocol::hub::GateObservation;

pub(super) fn record(conn: &mut Connection, request: &Request) -> Answer {
    let mut parsed: GateObservation = body(request)?;
    same_machine(request, &parsed.machine)?;
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(sql_failure)?;
    parsed.ticket = canonical(&tx, &parsed.ticket)?;
    let ticket = load(&tx, parsed.ticket.as_str())?;
    holds(&ticket, &parsed.session)?;
    if ticket.machine.as_ref() != Some(&parsed.machine) {
        return Err(conflict(
            "the sender does not hold the ticket tree",
            Some(&ticket),
        ));
    }
    ignite_store::hub::fix_outcomes::observe_gate(&tx, &parsed).map_err(|e| store_failure(&e))?;
    tx.commit().map_err(sql_failure)?;
    Ok(done())
}
