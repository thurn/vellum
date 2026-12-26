//! The input to `plan check`. Fleet clients build it locally. For a cloud session the hub
//! sends only live descendants and the facts about effort, dependencies and pins that
//! the report needs. File checks still run against the worker's own checkout.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::design::Overlap;
use crate::ids::TicketId;
use crate::pins::{Pins, from_labels};
use crate::protocol::tickets::{Edge, Graph, Status, Ticket, TicketType};
use crate::work_estimate::WorkRemaining;

#[derive(Serialize, Deserialize)]
pub struct Plan {
    pub epic: TicketId,
    /// Only live descendants need file checks. Closed work contributes to the forecast.
    pub tickets: Vec<Ticket>,
    pub forecast: String,
    pub ready: usize,
    /// Blocking edges within the live descendants.
    pub edges: Vec<Edge>,
    pub external: Vec<ExternalBlocker>,
    pub missing: Vec<UnknownPin>,
    /// Dependencies on tickets with live children, including those outside the plan.
    pub epic_edges: Vec<Edge>,
    /// The still open original parents of tickets moved into the plan.
    pub origins: HashSet<TicketId>,
    /// Names that the designs of this plan and another both claim ([`crate::design::overlaps`]).
    #[serde(default)]
    pub overlaps: Vec<Overlap>,
}

#[derive(Serialize, Deserialize)]
pub struct ExternalBlocker {
    pub src: TicketId,
    pub dst: TicketId,
    pub epic: TicketId,
}

#[derive(Serialize, Deserialize)]
pub struct UnknownPin {
    pub ticket: TicketId,
    pub machine: Option<String>,
    pub provider: Option<String>,
}

/// Follow the current parent links, including ancestors outside the checked epic.
fn ancestors<'a>(
    mut current: Option<&'a Ticket>,
    by_id: &'a HashMap<&TicketId, &'a Ticket>,
) -> impl Iterator<Item = &'a Ticket> {
    let mut seen = HashSet::new();
    std::iter::from_fn(move || {
        let node = current.take().filter(|node| seen.insert(&node.id))?;
        current = node.parent.as_ref().and_then(|id| by_id.get(id).copied());
        Some(node)
    })
}

impl Plan {
    pub fn new(
        epic: Ticket,
        tickets: Vec<Ticket>,
        graph: Graph,
        machines: impl Iterator<Item = String>,
        providers: impl Iterator<Item = String>,
    ) -> Self {
        let machines: HashSet<_> = machines.map(|name| name.to_ascii_lowercase()).collect();
        let providers: HashSet<_> = providers.map(|name| name.to_ascii_lowercase()).collect();
        let live = || tickets.iter().filter(|t| t.status != Status::Closed);
        let ids: HashSet<_> = live().map(|t| &t.id).collect();
        let ready = graph
            .tickets
            .iter()
            .filter(|t| t.ready && ids.contains(&t.ticket.id))
            .count();
        // The live graph omits closed tickets. Include them when following parent links.
        let by_id: HashMap<_, _> = tickets
            .iter()
            .chain([&epic])
            .chain(graph.tickets.iter().map(|t| &t.ticket))
            .map(|t| (&t.id, t))
            .collect();
        let open = |t: &&Ticket| t.status != Status::Closed;
        let parents: HashSet<_> = by_id
            .values()
            .copied()
            .filter(open)
            .filter_map(|t| t.parent.as_ref())
            .collect();
        let origins = live()
            .filter_map(|t| {
                t.id.parent()
                    .filter(|id| t.parent.as_ref() != Some(id) && by_id.get(id).is_some_and(open))
            })
            .collect();

        let mut sources = HashSet::new();
        let mut missing = Vec::new();
        for ticket in live().chain([&epic]) {
            let mut pins = Pins::default();
            for node in ancestors(Some(ticket), &by_id) {
                sources.insert(&node.id);
                let own = from_labels(&node.labels);
                pins.machine = pins.machine.or(own.machine);
                pins.provider = pins.provider.or(own.provider);
            }
            let machine = pins
                .machine
                .filter(|name| !machines.contains(&name.to_ascii_lowercase()));
            let provider = pins
                .provider
                .filter(|name| !providers.contains(&name.to_ascii_lowercase()));
            if ticket.id != epic.id && (machine.is_some() || provider.is_some()) {
                missing.push(UnknownPin {
                    ticket: ticket.id.clone(),
                    machine,
                    provider,
                });
            }
        }

        let outer_epic = |id: &TicketId| {
            ancestors(by_id.get(id).copied(), &by_id)
                .filter(|node| node.ticket_type == TicketType::Epic)
                .map(|node| &node.id)
                .last()
        };
        let mut edges = Vec::new();
        let mut external = Vec::new();
        let mut epic_edges = Vec::new();
        for edge in graph.edges.into_iter().filter(|edge| edge.kind.blocks()) {
            if !edge.external
                && sources.contains(&edge.src)
                && let Some(outer) = outer_epic(&edge.src)
                && outer_epic(&edge.dst) != Some(outer)
            {
                external.push(ExternalBlocker {
                    src: edge.src.clone(),
                    dst: edge.dst.clone(),
                    epic: outer.clone(),
                });
            }
            if ids.contains(&edge.src) {
                if parents.contains(&edge.dst) {
                    epic_edges.push(edge.clone());
                }
                if ids.contains(&edge.dst) {
                    edges.push(edge);
                }
            }
        }
        let mut remaining = WorkRemaining::default();
        for ticket in tickets.iter().chain([&epic]) {
            remaining.include(ticket);
        }
        let mut tickets = tickets;
        tickets.retain(|t| t.status != Status::Closed);
        Self {
            epic: epic.id,
            tickets,
            forecast: remaining.summary(),
            ready,
            edges,
            external,
            missing,
            epic_edges,
            origins,
            overlaps: Vec::new(),
        }
    }
}
