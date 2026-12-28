//! The allocation policy for the queue snapshot, including which work is parked.

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension};

use ignite_core::dispatch::{self, ReadyTicket, SavedWork};
use ignite_core::ids::TicketId;
use ignite_core::protocol::tickets::{REVERTED_KEY, Status, Ticket, TicketType};
use ignite_core::shares::{self, EpicDemand, Group};
use ignite_core::time::Timestamp;
use ignite_store::Result;
use ignite_store::hub::flaky_triage;
use ignite_store::hub::train::repairs::{self, Target};

use super::super::releasing::is_landing_retry;
use super::Snapshot;
use crate::upkeep::{justiciar, regressions};

/// The labels of tickets the hub files itself, which are offered whether or not an epic is
/// active. `hub` is on everything the hub files today (`upkeep::filing::HUB_LABEL`); the other
/// labels are the ones tickets filed before it carry, and `justiciar` marks the judge's
/// reports of faults in the system itself.
const HUB_FILED: [&str; 10] = [
    crate::upkeep::filing::HUB_LABEL,
    "regression",
    "improvement",
    "machine",
    "incomplete",
    "cache-audit",
    "graph-repair",
    "fleet",
    "flaky",
    dispatch::JUSTICIAR,
];

/// The label of a ticket set aside for a person, which no machine is offered.
const NEEDS_PERSON: &str = "needs:person";

/// What committed work `ticket` already has ([`SavedWork`]). A landing gate's checks write
/// `land` records with the ticket, so one such record means a worker judged the work complete
/// and started to land it. A freeze can refuse a landing before any checks run. The
/// release marker then records that the saved branch was ready to land.
pub(crate) fn saved_work(conn: &Connection, ticket: &Ticket) -> Result<SavedWork> {
    if ticket.metadata.contains_key(REVERTED_KEY) {
        return Ok(SavedWork::Finished);
    }
    if !ticket.metadata.contains_key(super::super::SAVED_BRANCH) {
        return Ok(SavedWork::None);
    }
    if is_landing_retry(ticket) {
        return Ok(SavedWork::Finished);
    }
    let gated = conn
        .query_row(
            "SELECT 1 FROM records WHERE ticket = ?1 AND verb = 'land' LIMIT 1",
            [ticket.id.as_str()],
            |_| Ok(()),
        )
        .optional()?
        .is_some();
    Ok(if gated {
        SavedWork::Finished
    } else {
        SavedWork::Unfinished
    })
}

/// Logs once per hub process that `ticket` was left out of the queue because reading it failed.
///
/// On December 17 one repair ticket whose release train had no repair deadline failed every
/// machine's request for work for 42 minutes, because the error from that one ticket failed the
/// whole answer. The queue now leaves such a ticket out and offers the rest.
pub(super) fn skip_unreadable(ticket: &TicketId, error: &ignite_store::StoreError) {
    static LOGGED: std::sync::Mutex<std::collections::BTreeSet<String>> =
        std::sync::Mutex::new(std::collections::BTreeSet::new());
    let message = format!("{ticket}: {error}");
    let first = LOGGED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .insert(message.clone());
    if first {
        eprintln!("ignite hub: the queue leaves out {message}");
    }
}

impl Snapshot {
    /// The group a ticket shares workers in: its ancestors that form a group
    /// ([`shares::forms_group`]), nearest first, through [`shares::group_of`].
    pub(super) fn group(&self, id: &TicketId) -> Group {
        let ancestors: Vec<(TicketId, Option<u32>)> = self
            .ancestors(id)
            .filter_map(|id| {
                let node = self.tree.nodes.get(&id)?;
                let workers = self.queued.in_force(&id, node.workers);
                shares::forms_group(node.container, node.closed, workers).then_some((id, workers))
            })
            .collect();
        if ancestors.is_empty()
            && let Some(source) = self.tree.nodes.get(id).and_then(|node| node.source)
            && self.allocations.sources.contains_key(&source)
        {
            return Group::Source(source);
        }
        shares::group_of(&ancestors)
    }

    /// A group's weight of workers, `None` when nobody set one. An epic in a queue has the weight
    /// of its place.
    pub(super) fn allocation(&self, group: &Group) -> Option<u32> {
        match group {
            Group::General => self.allocations.general,
            Group::Epic(id) => {
                let own = self.tree.nodes.get(id).and_then(|node| node.workers);
                self.queued.in_force(id, own)
            }
            Group::Source(source) => self.allocations.sources.get(source).copied(),
        }
    }

    /// Whether `id` is an urgent ticket in no weighted epic, which may go ahead of the groups'
    /// shares. An urgent child of a weighted epic is only ordered within its epic.
    pub(super) fn urgent_outside_epics(&self, id: &TicketId) -> bool {
        self.tree
            .nodes
            .get(id)
            .is_some_and(|node| node.urgent && !node.container)
            && match self.group(id) {
                group @ Group::Epic(_) => self.allocation(&group).is_none(),
                Group::General | Group::Source(_) => true,
            }
    }

    /// How many more urgent tickets may go ahead of the groups' shares now
    /// ([`shares::urgent_ahead`]), counting tickets in progress and reserved on every machine.
    pub(super) fn urgent_ahead(&self) -> u32 {
        let (mut held, mut working) = (0, 0);
        for (id, node) in &self.tree.nodes {
            if !node.container && (node.in_progress || self.reserved.contains_key(id.as_str())) {
                working += 1;
                held += u32::from(self.urgent_outside_epics(id));
            }
        }
        shares::urgent_ahead(held, working)
    }

    /// Apply the remaining handoff rules to a ready, unreserved ticket before
    /// matching it to a machine or keeping a build slot free for it. A ticket whose rules cannot
    /// be read is not offered, so one bad record never fails the whole queue.
    pub(super) fn offerable_work(
        &self,
        conn: &Connection,
        ticket: &Ticket,
        now: Timestamp,
    ) -> Option<SavedWork> {
        self.handoff(conn, ticket, now).unwrap_or_else(|error| {
            skip_unreadable(&ticket.id, &error);
            None
        })
    }

    fn handoff(
        &self,
        conn: &Connection,
        ticket: &Ticket,
        now: Timestamp,
    ) -> Result<Option<SavedWork>> {
        if ticket.status != Status::Open
            || ticket.assignee.is_some()
            || (self.triage_busy && flaky_triage::is_batch(ticket))
            || matches!(ticket.ticket_type, TicketType::Epic | TicketType::Milestone)
        {
            return Ok(None);
        }
        if self.requirements.is_regression(ticket.id.as_str())
            && regressions::passing(conn, ticket)?.is_some()
        {
            return Ok(None);
        }
        let saved = saved_work(conn, ticket)?;
        if self
            .parked(conn, ticket, &self.group(&ticket.id), saved, now)?
            .is_some()
        {
            return Ok(None);
        }
        Ok(Some(saved))
    }

    /// Automatic dispatch leaves parked tickets and work set aside for a person alone.
    /// A ticket started by name still follows the claim rules. A ticket whose `saved` work is
    /// [`SavedWork::Finished`] is not parked by its group's allocation: zero, or none, stops the group's
    /// new work, but finished work only needs landing and goes stale while it waits.
    pub(super) fn parked(
        &self,
        conn: &Connection,
        ticket: &Ticket,
        group: &Group,
        saved: SavedWork,
        now: Timestamp,
    ) -> Result<Option<&'static str>> {
        if ticket.labels.iter().any(|label| label == NEEDS_PERSON) {
            return Ok(Some("set aside for a person (needs:person)"));
        }
        if super::super::releasing::landing_retry_blocked(ticket, self.landing_freeze.as_ref()) {
            return Ok(Some("its saved landing is paused by the landings freeze"));
        }
        if self.parked_recovery.as_ref() == Some(&ticket.id) {
            return Ok(Some(
                "upkeep is waiting for tip verification to move master",
            ));
        }
        if crate::upkeep::incidents::parked(conn, ticket, now)? {
            return Ok(Some("the verifier is checking the candidate after repair"));
        }
        if ticket
            .labels
            .iter()
            .any(|label| label == repairs::LABEL || label == repairs::INFRASTRUCTURE_LABEL)
            && matches!(repairs::target(conn, &ticket.id)?, Target::Inactive)
        {
            return Ok(Some("the release repair is no longer active"));
        }
        if justiciar::parked_master_lag(conn, ticket, now)? {
            return Ok(Some("upkeep is handling the diagnosed master-lag alert"));
        }
        let regression = self.requirements.is_regression(ticket.id.as_str());
        if regression
            || self.tip_blockers.contains(ticket.id.as_str())
            || ticket
                .labels
                .iter()
                .any(|label| label == dispatch::JUSTICIAR)
        {
            return Ok(None);
        }
        if ticket.allocation == Some(0) {
            return Ok(Some("its allocation is zero"));
        }
        let source = self.tree.nodes.get(&ticket.id).and_then(|node| node.source);
        if source.is_some_and(|source| self.allocations.sources.get(&source) == Some(&0)) {
            return Ok(Some("its automated source has allocation zero"));
        }
        let allocation = self.allocation(group);
        if saved == SavedWork::Finished {
            return Ok(None);
        }
        if allocation == Some(0) {
            return Ok(Some(match group {
                Group::General => "the general pool has allocation zero",
                Group::Epic(_) => "its epic has allocation zero",
                Group::Source(_) => "its automated source has allocation zero",
            }));
        }
        let filed_by_hub = ticket.metadata.contains_key(REVERTED_KEY)
            || ticket
                .labels
                .iter()
                .any(|label| HUB_FILED.contains(&label.as_str()));
        Ok(
            (matches!(group, Group::Epic(_)) && allocation.is_none() && !filed_by_hub)
                .then_some("its epic has no allocation, so the pool is never offered it"),
        )
    }

    /// Each group's share, cap, ready tickets and tickets in progress or reserved, across every
    /// machine, for the groups that have a ready ticket. Sorted by group, so the input order that
    /// breaks ties is the same on every request.
    pub(super) fn demand(&self, ready: &[ReadyTicket]) -> Vec<EpicDemand> {
        let mut groups: BTreeMap<Group, EpicDemand> = BTreeMap::new();
        for ticket in ready {
            let group = ticket.epic.clone();
            let cap = match &group {
                Group::Epic(id) => self.cap(id),
                _ => None,
            };
            groups
                .entry(group.clone())
                .or_insert_with(|| EpicDemand {
                    allocation: self.allocation(&group),
                    epic: group,
                    max_workers: cap,
                    ready: 0,
                    held: 0,
                })
                .ready += 1;
        }
        for (id, node) in &self.tree.nodes {
            if (node.in_progress || self.reserved.contains_key(id.as_str()))
                && let Some(demand) = groups.get_mut(&self.group(id))
            {
                demand.held += 1;
            }
        }
        groups.into_values().collect()
    }
}

#[cfg(test)]
#[path = "dispatch_repair_offer_tests.rs"]
pub(super) mod repair_offer_tests;

#[cfg(test)]
#[path = "dispatch_shared_reads_tests.rs"]
mod shared_reads_tests;
