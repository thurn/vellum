//! Link a ticket's tests, gate, replay and builds. A baseline failure can
//! clear an earlier attribution before the landing record goes to the hub.

use super::ResultCache;
use ignite_core::ids::{CheckName, SessionId, TicketId};
use ignite_store::local::operation::{self, Operation};

impl ResultCache {
    pub(crate) fn machine(&self) -> &ignite_core::ids::MachineId {
        &self.machine
    }

    pub(crate) fn operation(
        &self,
        ticket: Option<&TicketId>,
        session: Option<&SessionId>,
        failed: &[CheckName],
        baseline: &[CheckName],
    ) -> Option<Operation> {
        let (ticket, session) = (ticket?, session?);
        let operation = operation::observe(
            &mut self.conn(),
            ticket,
            session,
            || {
                crate::clid::new_uuid()
                    .map_err(|e| ignite_store::StoreError::Invalid(e.to_string()))
            },
            failed,
            baseline,
        )
        .inspect_err(|e| eprintln!("ignite: could not save the operation for {ticket}: {e}"))
        .ok();
        if !failed.is_empty() || !baseline.is_empty() {
            // A legacy or disconnected hub may not accept this update. The
            // landing record also carries the local copy through push retries.
            let observation = ignite_core::protocol::hub::GateObservation {
                ticket: ticket.clone(),
                session: session.clone(),
                machine: self.machine.clone(),
                failed: failed.to_vec(),
                baseline: baseline.to_vec(),
            };
            if let Err(error) = self.hub.gate_observation(&observation) {
                eprintln!("ignite: could not share the gate history for {ticket}: {error}");
            }
        }
        operation
    }

    pub(crate) fn operation_id(
        &self,
        ticket: Option<&TicketId>,
        session: Option<&SessionId>,
    ) -> Option<String> {
        self.operation(ticket, session, &[], &[]).map(|op| op.id)
    }
}
