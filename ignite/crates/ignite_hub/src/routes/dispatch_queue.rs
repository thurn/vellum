//! The queue snapshot behind `POST /next`: every ready ticket as `ignite_core::dispatch` sees it,
//! each group's allocation of workers, whether improvements are under their share, and each idle
//! worker's last files. The hub keeps no model of a machine's load; it reads what the machine
//! says it has free and the tickets in the database.
//!
//! What the hub cannot know is left out rather than guessed:
//!
//! - Dispatch reads file paths and explicit crate scope from a ticket's body and acceptance
//!   criteria. Areas are the first two directories of those files because workspace package
//!   roots are in each machine's `ignite.toml`.
//! - Dispatch resolves machine and provider pins independently through the ticket's ancestors.
//! - The backlog's ratios for the improvement share come from `crate::rules::backlog`, which
//!   reads last week's use from `meta`, never from `metrics` inside this transaction.
//!
//! Not every ready ticket is offered (see [`Snapshot::offerable_work`]): only a ticket under an active
//! epic, under no epic, or one the hub filed itself, never one set aside for a person. While the
//! machine's hand-offs are paused only a ticket that holds `master` back is offered, and nothing
//! while every machine's are (see `dispatch_held.rs`).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use rusqlite::Connection;

use ignite_core::admission::{self, Worked};
use ignite_core::config::Os;
use ignite_core::dispatch::{self, ReadyTicket, SavedWork, TicketKind};
use ignite_core::dispatch_pressure::{Budget, DispatchPressure};
use ignite_core::fleet::{Allocations, FleetSettings, MachineState};
use ignite_core::ids::{CheckName, MachineId, SessionId, TicketId};
use ignite_core::pins::Pins;
use ignite_core::protocol::hub::{MachineFree, Reservation};
use ignite_core::protocol::tickets::{LandedWork, Saving, Ticket, TicketType};
use ignite_core::shares::{self, Group, Unit};
use ignite_core::time::Timestamp;
use ignite_store::hub::epic_queues::Weights;
use ignite_store::hub::train::{nomination, repairs};
use ignite_store::hub::{flaky_triage, fleet, fleet_settings, provider_usage, releases, tickets};
use ignite_store::{Result, StoreError};

use super::{families::Requirements, mix, placement, usage};
use crate::routes::checks::baseline::VERIFICATION_KEY;

#[path = "dispatch_allocation.rs"]
mod allocation;
#[cfg(test)]
pub(super) use allocation::repair_offer_tests::exclusion_conflict;
pub(crate) use allocation::saved_work;
#[path = "dispatch_held.rs"]
pub(super) mod held;
#[path = "dispatch_pins.rs"]
pub(in crate::routes::dispatch) mod pins;
use held::Paused;
#[path = "dispatch_capacity.rs"]
mod capacity;
#[path = "dispatch_named_files.rs"]
mod files;
#[path = "dispatch_improvements.rs"]
mod improvements;
use improvements::improvements_due;
#[path = "dispatch_shed.rs"]
pub(super) mod shed;
use files::areas;
pub use files::{
    crate_directories, edit_crates, named_files, named_files_in_repository, resolve_named_file,
    ticket_needs,
};
pub(super) use files::{named_implementation_files, resolved_files};

#[path = "dispatch_tree.rs"]
mod tree;
use tree::Tree;

#[path = "dispatch_bundle.rs"]
pub(in crate::routes::dispatch) mod bundle;

#[path = "dispatch_choice.rs"]
pub mod choice;
use choice::{Candidate, Cap, Choice, Pick, reserve};
#[path = "dispatch_snapshot.rs"]
pub(super) mod machine_snapshot;
#[path = "dispatch_placeable.rs"]
pub mod placeable;
#[path = "dispatch_view.rs"]
pub mod view;

const HOLDS_ONE: &str =
    "this machine already works a ticket that holds master back or verifies a staging failure";
const CHECKS_ONLY_IDLE: &str = "no ticket holding master back or verifying a staging failure \
                                needs this checks-only machine";

/// The ticket to reserve for `free`'s machine, or why there is none ([`dispatch::why_nothing`]).
/// It only reads, so it can run in a snapshot that holds no write lock; [`choice::commit`] then
/// writes the reservation after checking that the ticket is still free.
pub fn next(conn: &Connection, free: &MachineFree, now: Timestamp) -> Result<Choice> {
    let machine = free.machine.as_str();
    let settings = fleet_settings::settings(conn)?;
    let name = free.name.as_deref().unwrap_or(machine);
    let state = settings.machine(name).state;
    let paused = held::paused(conn, free, state, now)?;
    if paused == Paused::Everything {
        let reason = if state == MachineState::Off {
            "this machine is off"
        } else {
            "hand-offs are paused on every machine"
        };
        return Ok(Choice::wait(reason.to_owned()));
    }
    if free.room.is_none() {
        let retry = held::retry_reservation(conn, free, paused, now)?;
        let pick = match retry.found {
            Some(reservation) => Some(Pick::Again {
                reservation,
                blocked: retry.blocked,
            }),
            None if !retry.blocked.is_empty() => Some(Pick::Release(retry.blocked)),
            None => None,
        };
        if let Some(pick) = pick {
            return Ok(Choice {
                pick,
                deferrals: Vec::new(),
            });
        }
    }
    // A checks-only machine works one master blocker or baseline verification at a time; an
    // active one takes them all.
    if state == MachineState::ChecksOnly && held::holds_one(conn, machine)? {
        return Ok(Choice::wait(HOLDS_ONE.to_owned()));
    }
    let snapshot = Snapshot::load(conn, now)?;
    // A worker holding a reservation for another machine is not idle.
    let waiting: HashSet<String> = snapshot.reserved.values().cloned().collect();
    let mut free = free.clone();
    free.idle_workers
        .retain(|worker| !waiting.contains(worker.session.as_str()));
    let history = history(conn, machine)?;
    let landed = landed_files(conn)?;
    let capacity = capacity::read(
        conn,
        machine,
        &history,
        &landed,
        now,
        &snapshot.requirements,
        snapshot.budget(conn, free.pressure.as_ref(), &free, &landed, now)?,
    )?;
    let fallback = (state == MachineState::ChecksOnly)
        .then(|| held::Fallback::load(conn, &settings, &snapshot.heard, &free, now))
        .transpose()?;
    let mut ready =
        snapshot.ready_tickets_for(conn, &history, &landed, now, fallback.as_ref(), Some(&free));
    if free.cloud {
        for ticket in &mut ready {
            ticket.pins.refuse_cooling();
        }
    }
    let mut waiting_for_queue = Vec::new();
    if paused == Paused::MasterOnly {
        if state == MachineState::Active
            && free
                .pressure
                .as_ref()
                .is_some_and(DispatchPressure::queue_backlogged)
        {
            waiting_for_queue.extend(ready.extract_if(.., |ticket| !held::holds_master(ticket)));
        } else if let Some(fallback) = &fallback {
            ready.retain(|ticket| fallback.takes(ticket));
        } else {
            ready.retain(held::holds_master);
        }
    }
    if state == MachineState::ChecksOnly && ready.is_empty() {
        return Ok(Choice::wait(CHECKS_ONLY_IDLE.to_owned()));
    }
    dispatch_ready(
        conn,
        &free,
        now,
        &settings,
        &snapshot,
        &capacity,
        (paused, ready, waiting_for_queue),
    )
}

fn dispatch_ready(
    conn: &Connection,
    free: &MachineFree,
    now: Timestamp,
    settings: &FleetSettings,
    snapshot: &Snapshot,
    capacity: &capacity::Capacity<'_>,
    (paused, mut ready, mut waiting_for_queue): (Paused, Vec<ReadyTicket>, Vec<ReadyTicket>),
) -> Result<Choice> {
    let machine = free.machine.as_str();
    let epic_order = dispatch_groups(snapshot, &mut ready);
    let improvements = improvements_due(conn, machine)?;
    let holds = provider_usage::held(conn, settings, now)?;
    let placement = placement::Placement::load(conn, free, settings, &holds, &mut ready, now)?;
    let free = &MachineFree {
        free_cores: dispatch::room(free, &capacity.cores),
        ..free.clone()
    };
    let room = free
        .room
        .as_ref()
        .map(|room| {
            let loads = mix::loads(conn, settings, &holds, room, now)?;
            let pending = mix::pending(conn, machine, now)?;
            Ok::<_, StoreError>((room, loads, pending))
        })
        .transpose()?;
    let last_files = if room.is_none() {
        last_files(conn, machine)?
    } else {
        Vec::new()
    };
    let continuations = pins::continuations(conn, &ready, free.name.as_deref().unwrap_or(machine))?;
    let candidate_for = |ticket: &ReadyTicket| {
        let (session, provider) = if let Some((room, loads, pending)) = &room {
            if !ticket
                .pins
                .admits_machine(free.name.as_deref().unwrap_or(machine))
            {
                return None;
            }
            let provider = mix::choose(loads, room, *pending, ticket).ok()?.to_owned();
            let continued = continuations
                .get(&ticket.id)
                .filter(|(_, app)| *app == provider);
            (continued.map(|(session, _)| session.clone()), provider)
        } else {
            let session = dispatch::pick_worker(free, ticket, &last_files, |worker| {
                usage::legacy_blocker(settings, &holds, worker, ticket).is_none()
            })?;
            let provider = free
                .idle_workers
                .iter()
                .find(|worker| worker.session == session)?;
            (Some(session), provider.app.clone())
        };
        Some(Candidate {
            ticket: ticket.id.clone(),
            kind: ticket.kind,
            session,
            provider: Some(provider),
            master_blocker: held::holds_master(ticket),
            build_limit: capacity.budget.build_limit(),
        })
    };
    let eligible = || dispatch::eligible_tickets(free, &ready, &epic_order, improvements);
    let candidates = placement
        .order(eligible(), &capacity.budget)
        .filter_map(|ticket| Some((ticket, candidate_for(ticket)?)));
    let name = free.name.as_deref().unwrap_or(machine);
    let repair_can_start = |repair: &ReadyTicket| {
        candidate_for(repair).is_some() && capacity.budget.blocked(repair, name).is_none()
    };
    let chosen = capacity.choose(name, candidates, |ticket, candidate| {
        if let Some(reason) =
            held::defer_escalation(conn, paused, ticket, now, eligible, repair_can_start)?
        {
            return Ok(Some(reason));
        }
        placement.defer(conn, ticket, candidate.provider.as_deref(), now, snapshot)
    })?;
    let pick = match chosen {
        Some(Ok(candidate)) => {
            let chosen_ticket = ready.iter().find(|ticket| ticket.id == candidate.ticket);
            let build_guard = (!free.cloud
                && chosen_ticket.is_some_and(|ticket| ticket.needs_build_slot))
            .then(|| capacity.held.clone());
            let reserved_slot_note =
                chosen_ticket.and_then(|ticket| capacity.budget.reserved_slot_note(ticket, name));
            Pick::New {
                machine: free.machine.clone(),
                cap: epic_cap(snapshot, &candidate.ticket),
                build_guard,
                candidate,
                reserved_slot_note,
            }
        }
        Some(Err(reason)) => Pick::Wait(reason),
        // Only master blockers enter admission during a backlog. If none can be offered,
        // explain the pressure on the next ordinary ticket the machine could otherwise take.
        None => Pick::Wait(
            if waiting_for_queue.is_empty() {
                None
            } else {
                let order = dispatch_groups(snapshot, &mut waiting_for_queue);
                dispatch::eligible_tickets(free, &waiting_for_queue, &order, improvements)
                    .filter(|ticket| candidate_for(ticket).is_some())
                    .find_map(|ticket| capacity.budget.blocked(ticket, name))
            }
            .unwrap_or_else(|| {
                if let Some((room, loads, pending)) = &room {
                    dispatch::why_nothing_with_room(
                        free,
                        &ready,
                        &epic_order,
                        improvements,
                        |ticket| mix::choose(loads, room, *pending, ticket).err(),
                    )
                } else {
                    dispatch::next_for(free, &ready, &epic_order, improvements, &last_files)
                        .and_then(|handoff| {
                            usage::unavailable_reason(settings, &holds, free, &ready, &handoff)
                        })
                        .unwrap_or_else(|| dispatch::why_nothing(free, &ready, &epic_order))
                }
                .into()
            }),
        ),
    };
    Ok(Choice {
        pick,
        deferrals: placement.into_deferred(),
    })
}

/// The cap of the epic group of `ticket`, if it has one, with the group's tickets, so that the
/// write can check the epic is still under it.
fn epic_cap(snapshot: &Snapshot, ticket: &TicketId) -> Option<Cap> {
    let group = snapshot.group(ticket);
    let Group::Epic(epic) = &group else {
        return None;
    };
    let max_workers = snapshot.cap(epic)?;
    let members = snapshot
        .tree
        .nodes
        .keys()
        .filter(|id| snapshot.group(id) == group)
        .map(|id| id.as_str().to_owned())
        .collect();
    Some(Cap {
        max_workers,
        members,
    })
}

fn dispatch_groups(snapshot: &Snapshot, ready: &mut Vec<ReadyTicket>) -> Vec<Group> {
    let demand = snapshot.demand(ready);
    // Improvements and tickets that hold `master` back go ahead of the epic order and so skip
    // the share, but not a group's `--max-workers` cap. The write refuses a ticket over the cap,
    // so choosing one would keep the machine from every ticket behind it.
    let full: BTreeSet<&Group> = demand
        .iter()
        .filter(|group| group.max_workers.is_some_and(|cap| group.held >= cap))
        .map(|group| &group.epic)
        .collect();
    ready.retain(|ticket| {
        !full.contains(&ticket.epic)
            || !(held::holds_master(ticket) || ticket.kind == TicketKind::Improvement)
    });
    shares::epic_order(&demand)
}

/// Check live reservations and claims before deferring to a peer's heartbeat.
pub(super) fn peer_free_build_handoffs(
    conn: &Connection,
    machine: &str,
    now: Timestamp,
    pressure: &DispatchPressure,
    admit_cores: f64,
    snapshot: &Snapshot,
) -> Result<u32> {
    let worked = history(conn, machine)?;
    let landed = landed_files(conn)?;
    let stall_reserve = held::stall_reserve_for_machine(conn, machine, snapshot, &landed, now)?;
    let held = capacity::read(
        conn,
        machine,
        &worked,
        &landed,
        now,
        &snapshot.requirements,
        Budget::new(Some(pressure), Some(admit_cores), now).with_stall_reserve(stall_reserve),
    )?;
    Ok(held.budget.free_build_handoffs())
}

#[path = "dispatch_chain.rs"]
mod chain;
pub(super) use chain::{candidate_for_chain, chain_machine, chain_next};

/// Every ticket's place in the tree, the reservations and the chains of waiting tickets.
pub(super) struct Snapshot {
    tree: Arc<Tree>,
    allocations: Allocations,
    /// The weights that the epic queues give their epics.
    queued: Weights,
    /// Reserved tickets and the session each waits for.
    reserved: HashMap<String, String>,
    requirements: Requirements,
    /// The fleet settings' reservations, from provider to label.
    reservations: BTreeMap<String, String>,
    tip_blockers: HashSet<String>,
    /// The ticket the active train waits for to resolve a conflicting exclusion.
    exclusion_owner: Option<TicketId>,
    ready: Vec<TicketId>,
    triage_busy: bool,
    top_epic_weight: Option<u32>,
    landing_freeze: Option<ignite_core::protocol::emergency::Emergency>,
    parked_recovery: Option<TicketId>,
    /// The names, in lower case, of machines heard from within the fallback interval.
    heard: HashSet<String>,
    /// The names, in lower case, of machines that can land finished work pinned to them
    /// ([`pins::landers`]).
    landers: HashSet<String>,
    /// Each registered machine's operating system and check families, by its name in lower
    /// case ([`pins::machine_capabilities`]).
    machines: HashMap<String, (Os, Vec<String>)>,
}

impl Snapshot {
    fn load(conn: &Connection, now: Timestamp) -> Result<Snapshot> {
        let reserved = conn
            .prepare("SELECT ticket, session FROM reservations WHERE expires_at > ?1")?
            .query_map([now.to_string()], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        let heard = pins::heard_machines(conn, now)?;
        let landers = pins::landers(conn, &heard)?;
        let settings = fleet_settings::settings(conn)?;
        let queued = Weights::of(conn, &settings)?;
        Ok(Snapshot {
            tree: Tree::load(conn)?,
            top_epic_weight: held::top_epic_weight(conn, &queued)?,
            queued,
            allocations: settings.allocations.unwrap_or_default(),
            reservations: settings.reservations.unwrap_or_default(),
            reserved,
            requirements: Requirements::load(conn)?,
            tip_blockers: held::tip_blockers(conn)?,
            exclusion_owner: nomination::holding_owner(conn)?,
            ready: releases::offerable(conn, tickets::ready(conn, now)?)?,
            triage_busy: flaky_triage::slot_taken(conn, now)?,
            landing_freeze: super::releasing::landing_freeze(conn, now)?,
            parked_recovery: crate::upkeep::freeze::parked_recovery(conn, now)?,
            heard,
            landers,
            machines: pins::machine_capabilities(conn)?,
        })
    }

    /// Apply repository rules before considering the last worker for a continuation.
    fn effective_pins(&self, conn: &Connection, ticket: &Ticket, now: Timestamp) -> Result<Pins> {
        self.effective_pins_for(conn, ticket, None, now)
    }

    fn effective_pins_for(
        &self,
        conn: &Connection,
        ticket: &Ticket,
        asker: Option<&MachineFree>,
        now: Timestamp,
    ) -> Result<Pins> {
        let rules = &self.requirements.routing.provider_exclusions;
        let mut excluded = Vec::new();
        if !rules.is_empty() {
            let text = format!("{}\n{}", ticket.body, ticket.acceptance);
            let files = named_files(&text);
            let saved = saved_files(ticket);
            for (provider, rule) in rules {
                if rule.matches(&ticket.labels, &text, &files, &saved) {
                    excluded.push(provider.clone());
                }
            }
        }
        let reserved = pins::reserved_against(conn, ticket.id.as_str(), &self.reservations)?;
        excluded.extend(reserved.iter().map(|(provider, _)| provider.clone()));
        let bypass = (self.exclusion_owner.as_ref() == Some(&ticket.id))
            .then_some((&self.requirements.routing, asker));
        let mut pins = pins::effective(conn, ticket, &self.heard, now, &excluded, bypass)?;
        pins.reserved = reserved;
        Ok(pins)
    }

    /// Builds a [`Budget`] for `free`, reserving one build slot when `master` is held back by a
    /// ticket that `free` can run. Ephemeral cloud containers hold one ticket each and have no
    /// shared machine build pool to reserve a slot in.
    pub(super) fn budget<'a>(
        &self,
        conn: &Connection,
        pressure: Option<&'a DispatchPressure>,
        free: &MachineFree,
        landed: &[String],
        now: Timestamp,
    ) -> Result<Budget<'a>> {
        if free.cloud {
            return Ok(Budget::new(pressure, free.admit_cores, now));
        }
        let name = free.name.as_deref().unwrap_or(free.machine.as_str());
        let reserve =
            held::stall_reserve_for(conn, self, landed, (name, free.os, &free.families), now)?;
        let admit_cores = free.admit_cores.or_else(|| {
            pressure
                .and_then(|p| p.shared_cores)
                .is_none()
                .then(|| {
                    ignite_store::hub::capacity::for_machine(conn, free.machine.as_str(), now)
                        .ok()
                        .flatten()
                        .map(|(_, report)| report.admit_cores)
                        .filter(|cores| *cores > 0.0)
                })
                .flatten()
        });
        let budget = Budget::new(pressure, admit_cores, now).with_stall_reserve(reserve.is_some());
        if matches!(reserve, Some(held::Reserve::Master)) {
            return Ok(budget.with_verification_blockers(self.verification_blockers(conn)?));
        }
        Ok(budget)
    }

    /// The cap on a group's workers: the smallest `max_workers` of the group's own ticket and
    /// all its ancestors, so a cap on an outer epic limits the epics inside it.
    fn cap(&self, id: &TicketId) -> Option<u32> {
        std::iter::once(id.clone())
            .chain(self.ancestors(id))
            .filter_map(|id| self.tree.nodes.get(&id).and_then(|node| node.max_workers))
            .min()
    }

    /// The longest chain of live tickets waiting behind `id`.
    fn chain(&self, id: &str, memo: &mut HashMap<String, u32>, path: &mut HashSet<String>) -> u32 {
        if let Some(&known) = memo.get(id) {
            return known;
        }
        if !path.insert(id.to_owned()) {
            return 0;
        }
        let longest = self.tree.dependents.get(id).map_or(0, |dependents| {
            dependents
                .iter()
                .map(|dependent| 1 + self.chain(dependent, memo, path))
                .max()
                .unwrap_or(0)
        });
        path.remove(id);
        memo.insert(id.to_owned(), longest);
        longest
    }

    /// The ready tickets nobody holds or has reserved that may be offered to some machine,
    /// leaving out epics and milestones, which are containers rather than work. Each carries
    /// its effective pins, which `ignite_core::dispatch` matches against the asking machine,
    /// and labels that include any `tier:` and `effort:` it inherits.
    fn ready_tickets(
        &self,
        conn: &Connection,
        history: &[Worked],
        landed: &[String],
        now: Timestamp,
        fallback: Option<&held::Fallback<'_>>,
    ) -> Vec<ReadyTicket> {
        self.ready_tickets_for(conn, history, landed, now, fallback, None)
    }

    fn ready_tickets_for(
        &self,
        conn: &Connection,
        history: &[Worked],
        landed: &[String],
        now: Timestamp,
        fallback: Option<&held::Fallback<'_>>,
        asker: Option<&MachineFree>,
    ) -> Vec<ReadyTicket> {
        let mut memo = HashMap::new();
        let mut ready = Vec::new();
        let ahead = self.urgent_ahead();
        let mut offer = |id: &TicketId| -> Result<Option<ReadyTicket>> {
            let Some(mut ticket) = tickets::load(conn, id.as_str())? else {
                return Ok(None);
            };
            pins::add_inherited_model_labels(conn, &mut ticket)?;
            let Some(saved) = self.offerable_work(conn, &ticket, now) else {
                return Ok(None);
            };
            let mut pins = self.effective_pins_for(conn, &ticket, asker, now)?;
            let ahead_since = (ahead > 0 && self.urgent_outside_epics(id))
                .then(|| pins::ready_since(conn, &ticket))
                .transpose()?;
            pins::free_finished_landing(&mut pins, saved, &self.landers);
            pins.cooling = super::cloud_refusals::cooling(&ticket, now);
            let text = format!("{}\n{}", ticket.body, ticket.acceptance);
            let mut candidate = self.ready_ticket(ticket, pins, history, landed, &mut memo, now);
            candidate.saved_work = saved;
            candidate.ahead_since = ahead_since;
            let resolved = resolved_files(&candidate.files, landed);
            candidate.needs = self.requirements.needs(conn, id, &resolved, &text)?;
            Ok(fallback
                .is_none_or(|fallback| fallback.allows(&candidate))
                .then_some(candidate))
        };
        for id in &self.ready {
            if self.reserved.contains_key(id.as_str()) {
                continue;
            }
            // One ticket that cannot be read must not stop the whole fleet.
            match offer(id) {
                Ok(candidate) => ready.extend(candidate),
                Err(error) => allocation::skip_unreadable(id, &error),
            }
        }
        ready
    }

    /// The ticket's ancestors, nearest first, stopping at a cycle.
    fn ancestors(&self, id: &TicketId) -> impl Iterator<Item = TicketId> + '_ {
        let mut seen = HashSet::new();
        let mut parent = self.tree.nodes.get(id).and_then(|node| node.parent.clone());
        std::iter::from_fn(move || {
            let id = parent.take()?;
            if !seen.insert(id.clone()) {
                return None;
            }
            parent = self
                .tree
                .nodes
                .get(&id)
                .and_then(|node| node.parent.clone());
            Some(id)
        })
    }

    fn ready_ticket(
        &self,
        ticket: Ticket,
        pins: Pins,
        history: &[Worked],
        landed: &[String],
        memo: &mut HashMap<String, u32>,
        now: Timestamp,
    ) -> ReadyTicket {
        let text = format!("{}\n{}", ticket.body, ticket.acceptance);
        let batch = ignite_core::placement::is_batch(&ticket.body);
        let mut files = named_implementation_files(&text, landed);
        files::add_check_files(
            &mut files,
            self.requirements
                .checks(&ticket)
                .iter()
                .map(CheckName::as_str),
        );
        let resolved = resolved_files(&files, landed);
        let regression = self.requirements.is_regression(ticket.id.as_str());
        // A ticket pinned to a machine can only run on that machine's operating system, so, as
        // with `needs_os`, a family that never runs there is left to tip verification rather
        // than required. Requiring it kept every ticket that named a macOS-only input, such as
        // the frame calibration, off a Linux machine it was pinned to, and off every other one.
        let pinned = (pins.machine.as_deref())
            .and_then(|machine| self.machines.get(&machine.to_ascii_lowercase()));
        // Only the ticket's own `needs_os` ties it to one system: a landing gate never asks for
        // a result from a system other than its machine's.
        let needs_os = ticket.needs_os;
        let os = needs_os.or_else(|| pinned.map(|(os, _)| *os));
        let mut required = self.requirements.for_ticket(&ticket, os, &resolved);
        if let Some((_, runs)) = pinned.filter(|_| !required.explicit) {
            pins::limit_to_pinned_machine(&mut required.families, runs);
        }
        let expected_cores = expected_cores(&ticket, &resolved, history, now);
        let needs_build_slot =
            self.requirements
                .needs_build_slot(&ticket, os, expected_cores, &resolved);
        let saving = ticket
            .saving
            .as_ref()
            .and_then(|Saving { unit, amount, .. }| Unit::parse(unit).map(|unit| (unit, *amount)));
        let kind = if regression {
            TicketKind::Regression
        } else if ticket.saving.is_some() {
            TicketKind::Improvement
        } else {
            TicketKind::Ordinary
        };
        let group = self.group(&ticket.id);
        let own = ticket.local_allocation();
        let top_epic_p0 = self.top_epic_p0(&group, own);
        let holds_tip = self.tip_blockers.contains(ticket.id.as_str());
        ReadyTicket {
            pins,
            needs_os,
            kind,
            holds_tip,
            repairs_train: holds_tip
                && (self.exclusion_owner.as_ref() == Some(&ticket.id)
                    || ticket.labels.iter().any(|label| label == repairs::LABEL)),
            top_epic_p0,
            baseline_verification: ticket.metadata.contains_key(VERIFICATION_KEY),
            nightly_audit: ticket.metadata.contains_key("nightly_audit"),
            // The caller sets it from `allocation::saved_work`, which reads the records.
            saved_work: SavedWork::None,
            allocation: own.unwrap_or(shares::DEFAULT_TICKET_ALLOCATION),
            inherited_weight: own.is_none().then(|| {
                self.allocation(&group)
                    .unwrap_or(shares::DEFAULT_GENERAL_ALLOCATION)
            }),
            epic: group,
            // The caller sets it from `Snapshot::urgent_ahead`, which counts the held tickets.
            ahead_since: None,
            chain: self.chain(ticket.id.as_str(), memo, &mut HashSet::new()),
            created_at: ticket.created_at,
            expected_cores,
            needs_build_slot,
            families: required.families,
            explicit_families: required.explicit,
            files,
            saved_files: saved_files(&ticket),
            saving,
            labels: ticket.labels,
            id: ticket.id,
            // The caller sets it from `Requirements::needs`, which reads the labels.
            needs: Vec::new(),
            batch,
        }
    }
}

/// The paths a release recorded as changed on the ticket's saved branch ([`super::SAVED_FILES`]).
fn saved_files(ticket: &Ticket) -> Vec<String> {
    ticket
        .metadata
        .get(super::SAVED_FILES)
        .and_then(serde_json::Value::as_array)
        .map_or_default(|files| {
            files
                .iter()
                .filter_map(|file| file.as_str().map(str::to_owned))
                .collect()
        })
}

/// The ticket `id` as dispatch sees it when it could offer it to `machine`, or `None` when it
/// would offer it to no machine now: it is not open and ready, someone holds it or has reserved
/// it, it is set aside, or it is an epic or milestone. Unlike dispatch, it ignores whether the
/// ticket's group is under its share of workers.
pub(super) fn ready_one(
    conn: &Connection,
    id: &TicketId,
    machine: &str,
    now: Timestamp,
) -> Result<Option<ReadyTicket>> {
    let mut snapshot = Snapshot::load(conn, now)?;
    snapshot.ready.retain(|ready| ready == id);
    let history = history(conn, machine)?;
    let landed = landed_files(conn)?;
    Ok(snapshot
        .ready_tickets(conn, &history, &landed, now, None)
        .pop())
}

/// Ready, unreserved tickets in queue order as dispatch sees them for the cloud pseudo-machine,
/// ignoring worker-share limits and provider fleet shares.
pub(super) fn ready_for_cloud(
    conn: &Connection,
    machine: &str,
    now: Timestamp,
) -> Result<Vec<ReadyTicket>> {
    let snapshot = Snapshot::load(conn, now)?;
    let history = history(conn, machine)?;
    let landed = landed_files(conn)?;
    let mut ready = snapshot.ready_tickets(conn, &history, &landed, now, None);
    for ticket in &mut ready {
        ticket.pins.refuse_cooling();
    }
    let epic_order = dispatch_groups(&snapshot, &mut ready);
    let improvements = improvements_due(conn, machine)?;
    Ok(dispatch::order(&ready, &epic_order, improvements)
        .into_iter()
        .map(|(ticket, _)| ticket.clone())
        .collect())
}

/// A ticket's expected cores ([`admission::expected_cores`]) from the planner's figure, the
/// areas of `files`, the files it names, and the machine's `history`.
fn expected_cores(ticket: &Ticket, files: &[String], history: &[Worked], now: Timestamp) -> f64 {
    admission::expected_cores(ticket.cores, &areas(files), history, now)
}

#[path = "dispatch_usage_history.rs"]
mod usage_history;
pub(crate) use usage_history::landed_files;
use usage_history::{history, last_files};

fn pairs(conn: &Connection, sql: &str) -> Result<Vec<(String, String)>> {
    let mut statement = conn.prepare(sql)?;
    let rows = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<std::result::Result<_, _>>()?;
    Ok(rows)
}

fn parse_id(id: &str) -> Result<TicketId> {
    id.parse()
        .map_err(|_| StoreError::Invalid(format!("bad ticket ID {id}")))
}
