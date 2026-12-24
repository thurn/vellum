//! Temporary allocations: an update's `allocation_until`, which upkeep ends
//! (`ignite_core::allocation`).

use std::collections::BTreeMap;

use serde_json::{Value, json};

use ignite_core::allocation::{TEMPORARY_KEY, Temporary, Until};
use ignite_core::protocol::tickets::{Status, Ticket, TicketFields};
use ignite_core::time::Timestamp;

use super::{Run, Step, epic_queues, rejected};

impl Run<'_> {
    /// The metadata an update leaves on `ticket`, given what it already changes it to: with the
    /// end of a temporary allocation it sets, and without an earlier one when it edits the
    /// allocation. Refuses a positive allocation that is not temporary on an epic in a queue.
    pub(super) fn temporary_allocation(
        &self,
        ticket: &Ticket,
        fields: &TicketFields,
        metadata: Option<BTreeMap<String, Value>>,
    ) -> Step<Option<BTreeMap<String, Value>>> {
        let container = ticket.ticket_type.has_worker_share();
        let weight = fields
            .allocation
            .or_else(|| fields.workers.filter(|_| container));
        let earlier: Option<Temporary> = ticket
            .metadata
            .get(TEMPORARY_KEY)
            .and_then(|value| serde_json::from_value(value.clone()).ok());
        let Some(until) = &fields.allocation_until else {
            if weight.flatten().is_some_and(|weight| weight > 0) {
                epic_queues::refuse_own_weight(self.conn, &ticket.id)?;
            }
            // A plain ticket's priority is an older name for its allocation.
            let edited = weight.is_some() || (!container && fields.priority.is_some());
            if !edited || !ticket.metadata.contains_key(TEMPORARY_KEY) {
                return Ok(metadata);
            }
            let mut metadata = metadata.unwrap_or_else(|| ticket.metadata.clone());
            metadata.remove(TEMPORARY_KEY);
            return Ok(Some(metadata));
        };
        if weight.flatten().is_none() {
            return rejected("An end for the allocation (--until) needs a weight (--allocation)");
        }
        let own = if container {
            ticket.workers
        } else {
            ticket.allocation
        };
        let temporary = Temporary {
            until: self.until(until)?,
            // A second temporary weight still ends at the value before the first.
            restore: earlier.map_or(own, |earlier| earlier.restore),
            since: self.now,
        };
        let mut metadata = metadata.unwrap_or_else(|| ticket.metadata.clone());
        metadata.insert(TEMPORARY_KEY.to_owned(), json!(temporary));
        Ok(Some(metadata))
    }

    /// Reads an end: an RFC 3339 time still to come, or a ticket nobody has claimed yet.
    fn until(&self, text: &str) -> Step<Until> {
        if let Ok(at) = Timestamp::parse(text) {
            if at <= self.now {
                return rejected(format!("--until {text} has passed"));
            }
            return Ok(Until::Time(at));
        }
        let ticket = self.ticket(text)?;
        if matches!(ticket.status, Status::InProgress | Status::Closed) {
            return rejected(format!(
                "--until {}: it is already claimed or closed",
                ticket.id
            ));
        }
        Ok(Until::Ticket(ticket.id))
    }
}
