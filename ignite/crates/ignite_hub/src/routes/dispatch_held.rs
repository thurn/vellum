//! Which machines can take a ticket that holds `master` back.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use rusqlite::{Connection, params};

use ignite_core::config::Os;
use ignite_core::dispatch::{JUSTICIAR, ReadyTicket, TicketKind, families_fit, label};
use ignite_core::fleet::{FleetSettings, MachineState};
use ignite_core::ids::{MachineId, TicketId};
use ignite_core::mix::{self, ProviderLoad};
use ignite_core::plan_usage::{Hold, model_for_tier};
use ignite_core::protocol::hub::{MachineFree, ProviderOffer, Reservation};
use ignite_core::protocol::tickets::{INCIDENT_LABEL, Status, Ticket, TicketType};
use ignite_core::shares::{Group, forms_group, group_of, priority_band};
use ignite_core::time::Timestamp;
use ignite_store::Result;
use ignite_store::hub::epic_queues::Weights;
use ignite_store::hub::train::nomination::HOLDING_OWNER;
use ignite_store::hub::{candidate_round, capacity, emergency, fleet, provider_usage, tickets};

use super::super::releasing::{landing_freeze, landing_retry_blocked};
use super::{Snapshot, named_implementation_files, resolved_files};
use crate::routes::checks::baseline::VERIFICATION_KEY;
use crate::routes::dispatch::mix as dispatch_mix;
use crate::upkeep::filing::BLOCKED_TIPS_KEY;
use crate::upkeep::{incidents, justiciar, regressions};

/// The states of a regression whose check still fails, so that its ticket holds `master` back.
pub const FAILING: [&str; 2] = ["open", ignite_store::hub::tips::REOPENED];

// A finished tip or sealed train no longer gives its repairs precedence. The staging adaptation
// of a repair holds up its own train's join at first. If that train completes without it, the
// next train cannot be promoted until it has landed.
const HOLDS_TIP: &str = "EXISTS (
    SELECT 1 FROM json_each(t.metadata, '$.' || ?1) blocked
    JOIN tips ON tips.commit_sha = blocked.value
    WHERE tips.state IN ('seen', 'verifying')
) OR EXISTS (
    SELECT 1 FROM train_repairs r JOIN train_records tr ON tr.id=r.train
    WHERE r.ticket=t.id AND json_array_length(r.repair_json,'$.evidence') > 0
      AND json_extract(tr.record_json,'$.phase') IN ('verifying','repairing')
) OR EXISTS (
    SELECT 1 FROM train_records tr
    WHERE tr.id = json_extract(t.metadata,'$.train_adaptation.train')
      AND json_extract(tr.record_json,'$.phase') != 'complete'
) OR t.id IN (
    SELECT json_extract(d.disposition_json,'$.staging.adaptation') FROM train_dispositions d
)";

/// [`HOLDS_TIP`], or the train waits for the ticket to resolve a conflicting exclusion.
fn holds_tip() -> String {
    format!("{HOLDS_TIP} OR t.id IN ({HOLDING_OWNER})")
}

pub(super) fn tip_blockers(conn: &Connection) -> Result<HashSet<String>> {
    let mut select = conn.prepare_cached(&format!(
        // `!= 'closed'` lets SQLite use the index of live tickets instead of reading every one.
        "SELECT t.id FROM tickets t
         WHERE t.status = 'open' AND t.status != 'closed' AND ({})",
        holds_tip()
    ))?;
    Ok(select
        .query_map([BLOCKED_TIPS_KEY], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}

/// How far a pause limits what a machine is offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paused {
    /// Every ready ticket may be offered.
    No,
    /// Only a ticket that holds `master` back, while the machine holds none already.
    MasterOnly,
    /// Nothing at all.
    Everything,
}

/// A daemon can ask for master blockers only even on an Active machine, for example when
/// its commands are waiting for cores. Only `ChecksOnly` machines defer to `Active` machines.
/// `ignite pool pause --all --except-holding-master` limits every machine to master blockers,
/// so the regression and justiciar tickets that would get `master` moving still start.
pub fn paused(
    conn: &Connection,
    free: &MachineFree,
    state: MachineState,
    now: Timestamp,
) -> Result<Paused> {
    let fleet = fleet::fleet_pause(conn, now)?;
    Ok(
        if state == MachineState::Off || fleet == fleet::FleetPause::Everything {
            Paused::Everything
        } else if state == MachineState::ChecksOnly
            || free.master_only
            || fleet == fleet::FleetPause::ExceptHoldingMaster
        {
            Paused::MasterOnly
        } else {
            Paused::No
        },
    )
}

/// What a checks-only machine may take: the tickets that hold `master` back and, unless the
/// machine or the fleet asked for those alone, requests to verify a staging failure.
pub(super) struct Fallback<'a> {
    free: &'a MachineFree,
    verifications: bool,
    settings: &'a FleetSettings,
    holds: BTreeMap<String, Vec<Hold>>,
    active: Vec<ActiveMachine>,
}

struct ActiveMachine {
    name: String,
    os: Os,
    families: Vec<String>,
    providers: Providers,
}

enum Providers {
    Reported {
        offers: Vec<ProviderOffer>,
        loads: Vec<ProviderLoad>,
    },
    Legacy(Vec<String>),
}

impl<'a> Fallback<'a> {
    pub(super) fn load(
        conn: &Connection,
        settings: &'a FleetSettings,
        heard: &HashSet<String>,
        free: &'a MachineFree,
        now: Timestamp,
    ) -> Result<Self> {
        let reports = capacity::latest(conn, now)?;
        let holds = provider_usage::held(conn, settings, now)?;
        let active = fleet::machines(conn)?
            .into_iter()
            .filter(|machine| {
                machine.id != free.machine.as_str()
                    && settings.machine(&machine.name).state == MachineState::Active
                    && heard.contains(&machine.name.to_ascii_lowercase())
            })
            .map(|machine| {
                let report = machine
                    .id
                    .parse::<MachineId>()
                    .ok()
                    .and_then(|id| reports.get(&id));
                let providers = if let Some(report) = report {
                    let offers = dispatch_mix::offers(report);
                    let loads = dispatch_mix::peer_loads(&offers, settings, &holds);
                    Providers::Reported { offers, loads }
                } else {
                    let mut names: Vec<String> =
                        serde_json::from_str(&machine.cli_apps).unwrap_or_default();
                    if names.is_empty() {
                        // Older daemons did not list their CLIs, but identified each worker.
                        names.extend(
                            fleet::workers(conn, &machine.id)?
                                .into_iter()
                                .map(|worker| worker.app),
                        );
                    }
                    Providers::Legacy(names)
                };
                let (os, families) =
                    fleet::parse_dispatch_capabilities(&machine.os, &machine.families)?;
                Ok(ActiveMachine {
                    name: machine.name,
                    os,
                    families,
                    providers,
                })
            })
            .collect::<Result<_>>()?;
        // A cloud landing that reproduced a check failure at staging waits for the fleet to
        // confirm it, and on a platform where every machine is checks-only nothing else would
        // run that short check. A pause that keeps every machine to master blockers still wins.
        let verifications =
            !free.master_only && fleet::fleet_pause(conn, now)? == fleet::FleetPause::None;
        Ok(Self {
            free,
            verifications,
            settings,
            holds,
            active,
        })
    }

    /// Whether the checks-only machine takes this kind of ticket at all.
    pub(super) fn takes(&self, ticket: &ReadyTicket) -> bool {
        holds_master(ticket) || (self.verifications && ticket.baseline_verification)
    }

    /// Defer to an active machine that satisfies the ticket's OS, check families, pins and
    /// model. Worker room and busy cores do not affect precedence for master blockers.
    pub(super) fn allows(&self, ticket: &ReadyTicket) -> bool {
        let name = self
            .free
            .name
            .as_deref()
            .unwrap_or(self.free.machine.as_str());
        self.takes(ticket)
            && ignite_core::dispatch::os_and_families_fit(self.free, ticket)
            && ticket.pins.admits_machine(name)
            && !self.active.iter().any(|machine| {
                ticket.pins.admits_machine(&machine.name)
                    && ticket.platform_fits(machine.os, &machine.families)
                    && self.provider_fits(&machine.providers, ticket)
            })
    }

    fn provider_fits(&self, providers: &Providers, ticket: &ReadyTicket) -> bool {
        let tier = label(&ticket.labels, "tier:");
        match providers {
            Providers::Reported { offers, loads } => {
                mix::choose(loads, offers, tier, &ticket.pins).is_ok()
            }
            Providers::Legacy(names) => names.iter().any(|name| {
                ticket.pins.admits_provider(name)
                    && self
                        .settings
                        .provider(name)
                        .takes_ticket(ticket.pins.pinned_to_provider(name))
                    && self.holds.get(name).is_none_or(|holds| {
                        let model_ids = BTreeMap::new();
                        let model = model_for_tier(name, tier, &model_ids, None);
                        holds.iter().all(|hold| !hold.holds_model(model))
                    })
            }),
        }
    }
}

/// Whether the ticket holds `master` back: a justiciar ticket, a failing regression, a repair
/// reported by tip verification, or a staging adaptation or exclusion owner that a train waits
/// for.
pub fn holds_master(ticket: &ReadyTicket) -> bool {
    ticket.holds_tip
        || ticket.kind == TicketKind::Regression
        || ticket.labels.iter().any(|l| l == JUSTICIAR)
}

/// A checks-only machine has one repair slot. Compare the escalation with its own
/// regression so other emergencies keep their usual place in the queue.
pub(super) fn defer_escalation<'a, I: Iterator<Item = &'a ReadyTicket>>(
    conn: &Connection,
    paused: Paused,
    ticket: &ReadyTicket,
    now: Timestamp,
    eligible: impl FnOnce() -> I,
    can_start: impl Fn(&ReadyTicket) -> bool,
) -> Result<Option<String>> {
    let yields = paused == Paused::MasterOnly
        && ticket.labels.iter().any(|label| label == JUSTICIAR)
        && justiciar::yields_to_repair(conn, ticket.id.as_str(), now, |regression| {
            eligible().any(|repair| {
                repair.id.as_str() == regression
                    && repair.kind == TicketKind::Regression
                    && can_start(repair)
            })
        })?;
    Ok(yields.then(|| "the regression can use this machine's repair slot".to_owned()))
}

fn has_blocker(conn: &Connection, filter: &str, key: &str) -> Result<bool> {
    let mut query = conn.prepare_cached(&format!(
        "SELECT EXISTS (SELECT 1 FROM tickets t WHERE ({filter})
         AND ({}
           OR t.id IN (SELECT ticket FROM regressions WHERE state IN (?2, ?3))
           OR EXISTS (SELECT 1 FROM json_each(t.labels) WHERE value = ?4)))",
        holds_tip()
    ))?;
    Ok(query.query_row(
        params![BLOCKED_TIPS_KEY, FAILING[0], FAILING[1], JUSTICIAR, key],
        |row| row.get(0),
    )?)
}

/// Whether the ticket with ID `id` holds `master` back, as [`holds_master`] says of a ready one.
pub(super) fn holds_master_id(conn: &Connection, id: &str) -> Result<bool> {
    has_blocker(conn, "t.id = ?5", id)
}

/// The highest positive worker allocation among open or in-progress epics, their own or from a
/// queue.
pub fn top_epic_weight(conn: &Connection, queued: &Weights) -> Result<Option<u32>> {
    let mut query = conn.prepare_cached(
        "SELECT MAX(workers) FROM tickets
         WHERE type = 'epic' AND status != 'closed' AND workers > 0",
    )?;
    let own: Option<u32> = query.query_row([], |row| row.get(0))?;
    Ok(own.max(queued.largest()))
}

/// Whether `ticket` is a P0 ticket under an active epic with the top worker allocation.
pub fn is_top_epic_p0(conn: &Connection, ticket: &Ticket) -> Result<bool> {
    if priority_band(ticket.local_allocation()) != 0 {
        return Ok(false);
    }
    let queued = Weights::load(conn)?;
    let Some(top_weight) = top_epic_weight(conn, &queued)? else {
        return Ok(false);
    };
    let mut seen = HashSet::new();
    let mut parent = ticket.parent.clone();
    let mut ancestors = Vec::new();
    while let Some(id) = parent.take() {
        if !seen.insert(id.clone()) {
            break;
        }
        let Some(node) = tickets::load(conn, id.as_str())? else {
            break;
        };
        let active = node.status != Status::Closed;
        let workers = queued.in_force(&id, node.workers).filter(|_| active);
        let container = matches!(
            node.ticket_type,
            TicketType::Epic | TicketType::Milestone | TicketType::Meta
        );
        if forms_group(container, !active, workers) {
            ancestors.push((id, workers));
        }
        parent = node.parent;
    }
    let Group::Epic(epic) = group_of(&ancestors) else {
        return Ok(false);
    };
    Ok(ancestors
        .iter()
        .any(|(id, workers)| id == &epic && *workers == Some(top_weight)))
}

/// Non-closed tickets holding `master` back: failing regressions, tip blockers, justiciar or
/// incident tickets, and the active emergency or freeze ticket.
pub fn master_held_ids(conn: &Connection, now: Timestamp) -> Result<Vec<String>> {
    let mut select = conn.prepare_cached(&format!(
        "SELECT t.id FROM tickets t WHERE t.status != 'closed'
         AND ({}
           OR t.id IN (SELECT ticket FROM regressions WHERE state IN (?2, ?3))
           OR EXISTS (SELECT 1 FROM json_each(t.labels) WHERE value IN (?4, ?5)))",
        holds_tip()
    ))?;
    let mut ids: Vec<String> = select
        .query_map(
            params![
                BLOCKED_TIPS_KEY,
                FAILING[0],
                FAILING[1],
                JUSTICIAR,
                INCIDENT_LABEL
            ],
            |row| row.get(0),
        )?
        .collect::<rusqlite::Result<_>>()?;
    if let Some(active) = emergency::in_force(conn, now)? {
        let id = active.ticket.to_string();
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    Ok(ids)
}

/// Whether `master` is held back by any regression, incident, justiciar or freeze ticket.
pub fn master_is_held(conn: &Connection, now: Timestamp) -> Result<bool> {
    Ok(!master_held_ids(conn, now)?.is_empty())
}

/// Which build tickets upkeep may take back for a ticket that waits for a build slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShedRight {
    /// P0 work too: a justiciar, an incident or the ticket of the emergency in force.
    AnyPriority,
    /// Only work below P0: a ticket that holds `master` back or a nightly audit.
    BelowP0,
}

/// What upkeep may take back for `ticket` when it waits too long for a build slot, or `None`
/// when it takes back nothing, however high the ticket ranks in its epic.
pub fn stall_shed_right(
    conn: &Connection,
    ticket: &Ticket,
    now: Timestamp,
) -> Result<Option<ShedRight>> {
    if ticket
        .labels
        .iter()
        .any(|l| l == JUSTICIAR || l == INCIDENT_LABEL)
        || emergency::in_force(conn, now)?.is_some_and(|e| e.ticket == ticket.id)
    {
        return Ok(Some(ShedRight::AnyPriority));
    }
    let below_p0 =
        ticket.metadata.contains_key("nightly_audit") || holds_master_id(conn, ticket.id.as_str())?;
    Ok(below_p0.then_some(ShedRight::BelowP0))
}

/// Whether `ticket` may use a reserved stall build slot, and is itself spared by a shed: every
/// ticket with a [`stall_shed_right`], and (while `master` is held back) a P0 ticket of the
/// active top-weight epic.
pub fn is_stall_priority(conn: &Connection, ticket: &Ticket, now: Timestamp) -> Result<bool> {
    Ok(stall_shed_right(conn, ticket, now)?.is_some()
        || (master_is_held(conn, now)? && is_top_epic_p0(conn, ticket)?))
}

/// Open, unreserved nightly audit tickets that still need a worker.
fn open_nightly_audit_ids(conn: &Connection, now: Timestamp) -> Result<Vec<String>> {
    let mut select = conn.prepare_cached(
        "SELECT t.id FROM tickets t
         WHERE t.status = 'open' AND t.status != 'closed'
           AND t.assignee IS NULL
           AND (t.allocation IS NULL OR t.allocation > 0)
           AND json_extract(t.metadata, '$.nightly_audit') IS NOT NULL
           AND NOT EXISTS (
               SELECT 1 FROM reservations r WHERE r.ticket = t.id AND r.expires_at > ?1
           )",
    )?;
    Ok(select
        .query_map([now.to_string()], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}

impl Snapshot {
    pub(super) fn top_epic_p0(&self, group: &Group, allocation: Option<u32>) -> bool {
        priority_band(allocation) == 0
            && self.top_epic_weight.is_some_and(|top| {
                matches!(group, Group::Epic(epic)
                    if self.allocation(group) == Some(top)
                        && self.tree.nodes.get(epic).is_some_and(|node| !node.closed))
            })
    }

    /// The acceptance child waits directly on the work filed under its epic. Ignore old
    /// verification rounds and dependencies outside the epic's worker group.
    pub(super) fn verification_blockers(&self, conn: &Connection) -> Result<BTreeSet<TicketId>> {
        let mut query = conn.prepare_cached(
            "SELECT id FROM tickets WHERE status != 'closed'
             AND json_extract(metadata, '$.verifies_acceptance') = parent",
        )?;
        let mut verifiers = BTreeMap::new();
        for row in query.query_map([], |row| row.get::<_, String>(0))? {
            let id = row?;
            let Some(ticket) = tickets::load(conn, &id)? else {
                continue;
            };
            let group = self.group(&ticket.id);
            if self.top_epic_p0(&group, ticket.local_allocation())
                && matches!(&group, Group::Epic(epic) if Some(epic) == ticket.parent.as_ref())
            {
                verifiers.insert(id, group);
            }
        }
        let mut blockers = BTreeSet::new();
        for id in &self.ready {
            let Some(waiters) = self.tree.dependents.get(id.as_str()) else {
                continue;
            };
            if waiters
                .iter()
                .filter_map(|w| verifiers.get(w))
                .any(|group| *group == self.group(id))
            {
                blockers.insert(id.clone());
            }
        }
        Ok(blockers)
    }
}

pub(super) enum Reserve {
    Master,
    NightlyAudit,
}

/// Whether `machine` (`name`, `os`, `families`) can run any ticket currently holding `master`
/// back or an open nightly audit, so one build slot should be kept free on it.
pub(super) fn stall_reserve_for(
    conn: &Connection,
    snapshot: &Snapshot,
    landed: &[String],
    (name, os, families): (&str, Os, &[String]),
    now: Timestamp,
) -> Result<Option<Reserve>> {
    // A staging failure retains its owner and queue priority while it is staffed
    // or deferred. On a release train only a handoff the queue can offer needs
    // another slot. Legacy promotion and nightly audits keep their own rules.
    let train = candidate_round::train_enabled(conn)?;
    for (id, reason) in master_held_ids(conn, now)?
        .into_iter()
        .map(|id| (id, Reserve::Master))
        .chain(
            open_nightly_audit_ids(conn, now)?
                .into_iter()
                .map(|id| (id, Reserve::NightlyAudit)),
        )
    {
        let Some(ticket) = tickets::load(conn, &id)? else {
            continue;
        };
        if train && matches!(reason, Reserve::Master) {
            if !snapshot.ready.contains(&ticket.id)
                || snapshot.reserved.contains_key(&id)
                || snapshot.offerable_work(conn, &ticket, now).is_none()
            {
                continue;
            }
        } else if incidents::parked(conn, &ticket, now)? {
            continue;
        }
        let pins = snapshot.effective_pins(conn, &ticket, now)?;
        if !pins.admits_machine(name) || ticket.needs_os.is_some_and(|needed| needed != os) {
            continue;
        }
        let text = format!("{}\n{}", ticket.body, ticket.acceptance);
        let files = named_implementation_files(&text, landed);
        let resolved = resolved_files(&files, landed);
        let required = snapshot
            .requirements
            .for_ticket(&ticket, ticket.needs_os, &resolved);
        if families_fit(&required.families, os, families) {
            return Ok(Some(reason));
        }
    }
    Ok(None)
}

/// Whether the registered `machine` (by ID) should reserve a build slot while `master` is held
/// back.
pub(super) fn stall_reserve_for_machine(
    conn: &Connection,
    machine: &str,
    snapshot: &Snapshot,
    landed: &[String],
    now: Timestamp,
) -> Result<bool> {
    let Some((name, os, families)) = fleet::dispatch_capabilities(conn, machine)? else {
        return Ok(false);
    };
    Ok(stall_reserve_for(conn, snapshot, landed, (&name, os, &families), now)?.is_some())
}

/// What [`retry_reservation`] found among the idle workers' live reservations.
#[derive(Default)]
pub(super) struct Retry {
    /// The reservation to give again, with `master_blocker` as it is now.
    pub found: Option<Reservation>,
    /// Reservations that may no longer start, to be released: during a landings freeze, while
    /// the ticket is the parked recovery, or once its regression passes.
    pub blocked: Vec<Reservation>,
}

/// Replays a reservation whose reply was lost. If the requester is limited to master blockers,
/// it can retry an offer that still holds master back. It only reads: the caller releases
/// [`Retry::blocked`] and corrects the found reservation's `master_blocker` while it holds the
/// write lock.
pub(super) fn retry_reservation(
    conn: &Connection,
    free: &MachineFree,
    paused: Paused,
    now: Timestamp,
) -> Result<Retry> {
    let machine = free.machine.as_str();
    let freeze = landing_freeze(conn, now)?;
    let mut retry = Retry::default();
    for worker in &free.idle_workers {
        let Some(mut reservation) =
            fleet::reservation_for_worker(conn, machine, worker.session.as_str())?
        else {
            continue;
        };
        if let Some(ticket) = tickets::load(conn, reservation.ticket.as_str())?
            && (landing_retry_blocked(&ticket, freeze.as_ref())
                || crate::upkeep::freeze::parked_recovery(conn, now)?.as_ref() == Some(&ticket.id)
                || incidents::parked(conn, &ticket, now)?
                || justiciar::parked_master_lag(conn, &ticket, now)?
                || regressions::passing(conn, &ticket)?.is_some())
        {
            retry.blocked.push(reservation);
            continue;
        }
        reservation.master_blocker = has_blocker(conn, "t.id = ?5", reservation.ticket.as_str())?;
        if paused == Paused::No || reservation.master_blocker {
            retry.found = Some(reservation);
            return Ok(retry);
        }
    }
    Ok(retry)
}

/// Whether `machine` already works or has reserved a ticket that holds `master` back or
/// verifies a staging failure, so that a checks-only machine gives such tickets to one worker
/// at a time.
pub fn holds_one(conn: &Connection, machine: &str) -> Result<bool> {
    let mut verifying = conn.prepare_cached(
        "SELECT EXISTS (SELECT 1 FROM tickets t
         WHERE ((t.status = 'in_progress' AND t.machine = ?1)
             OR t.id IN (SELECT ticket FROM reservations WHERE machine = ?1))
         AND json_extract(t.metadata, '$.' || ?2) IS NOT NULL)",
    )?;
    Ok(
        verifying.query_row(params![machine, VERIFICATION_KEY], |row| row.get(0))?
            || has_blocker(
                conn,
                "(t.status = 'in_progress' AND t.machine = ?5)
                 OR t.id IN (SELECT ticket FROM reservations WHERE machine = ?5)",
                machine,
            )?,
    )
}

#[cfg(test)]
#[path = "dispatch_held_tests.rs"]
mod tests;
