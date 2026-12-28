//! Dispatch: which ready ticket goes to which machine's free worker slot, by the hub's own order
//! (`ignite_core::dispatch`) and epic shares (`ignite_core::shares`), and how many slots each
//! machine has.
//!
//! Assumptions:
//!
//! - A machine has its snapshot `worker_slots`, or the scenario's `[fleet]` `workers`, while it is
//!   `active`; a `checks-only` or `off` machine takes no worker. The state is read as the world
//!   reads it (`World::machine_state`): the scenario's override, else the snapshot's span, else
//!   `active`.
//! - A `cloud` machine takes workers only between its first and last record when
//!   `[fleet] cloud = "snapshot"`, never when `"off"`, and with `cloud = N` the first cloud
//!   machine of the snapshot holds `N` slots for the whole run and the others none: the
//!   snapshot records each container as a machine, and a fixed count needs only one of them.
//! - Every ready ticket fits every machine's cores and platform: the snapshot holds no ticket's
//!   expected cores, pins, needs or required families, so admission never refuses one. The
//!   hub's improvement share is not modelled (the snapshot marks no improvement ticket), and no
//!   ticket is pinned to a tier, so any worker suits any ticket.
//! - A ticket released with its landing saved because the freeze refused it is not offered
//!   while the freeze still refuses it, as `ignite release --hold-until freeze` holds it
//!   (`docs/ignite.md`: "A saved landing still waits while the freeze blocks it"). Offered at
//!   once, it was claimed and released again at every dispatch.
//! - Among a machine's free slots, `dispatch::pick_worker` chooses the one whose last ticket
//!   shared the most files, as the hub does among idle workers.
//! - An epic's allocation is its snapshot `allocations` row in force (the latest at or before
//!   the moment), rounded; an epic with none counts as 1, as `shares` says. A ticket's
//!   allocation within its group is its snapshot `allocation`, and without one follows its
//!   priority (`shares::legacy_priority`).
//! - An urgent ticket in no weighted epic goes ahead of the shares as the hub's does. The
//!   simulation keeps no time at which a ticket became ready, so the oldest goes first.

use std::collections::BTreeMap;

use ignite_core::config::Os;
use ignite_core::dispatch::{self, ReadyTicket, SavedWork, TicketKind};
use ignite_core::ids;
use ignite_core::pins::Pins;
use ignite_core::protocol::hub::{IdleWorker, MachineFree};
use ignite_core::shares::{self, EpicDemand, Group};

use crate::events::{FiledKind, MachineId, TicketId};
use crate::scenario::{Cloud, CloudMode, MachineState, Scenario};
use crate::snapshot::Snapshot;
use crate::state::{State, TicketStatus};
use crate::time::SimTime;

use super::supply::Book;

/// One machine's worker slots as dispatch sees them.
#[derive(Clone, Debug)]
pub(super) struct Seat {
    pub id: MachineId,
    pub name: String,
    os: Os,
    cloud: bool,
    /// The first cloud machine of the snapshot, which holds `cloud = N` slots.
    first_cloud: bool,
    span: (Option<SimTime>, Option<SimTime>),
    row_slots: u32,
    states: Vec<(SimTime, Option<SimTime>, MachineState)>,
}

impl Seat {
    pub fn all(snapshot: &Snapshot) -> Vec<Seat> {
        let mut seen_cloud = false;
        snapshot
            .machines
            .iter()
            .enumerate()
            .map(|(index, row)| {
                let cloud = row.kind == "cloud";
                let first_cloud = cloud && !seen_cloud;
                seen_cloud |= cloud;
                let mut states: Vec<_> = snapshot
                    .machine_states
                    .iter()
                    .filter(|s| s.machine == row.name)
                    .map(|s| {
                        (
                            SimTime::from_timestamp(s.began),
                            s.ended.map(SimTime::from_timestamp),
                            parse_state(&s.state),
                        )
                    })
                    .collect();
                states.sort_by_key(|&(began, _, _)| began);
                Seat {
                    id: MachineId(u32::try_from(index).unwrap_or(u32::MAX)),
                    name: row.name.clone(),
                    os: match row.os.as_str() {
                        "macos" => Os::Macos,
                        "windows" => Os::Windows,
                        _ => Os::Linux,
                    },
                    cloud,
                    first_cloud,
                    span: (
                        row.first.map(SimTime::from_timestamp),
                        row.last.map(SimTime::from_timestamp),
                    ),
                    row_slots: row.worker_slots,
                    states,
                }
            })
            .collect()
    }

    fn state_at(&self, now: SimTime, scenario: &Scenario) -> MachineState {
        if let Some(state) = scenario.fleet.machine.get(&self.name).and_then(|o| o.state) {
            return state;
        }
        self.states
            .iter()
            .rev()
            .find(|&&(began, ended, _)| began <= now && ended.is_none_or(|e| now < e))
            .map_or(MachineState::Active, |&(_, _, state)| state)
    }

    /// The worker slots the machine has at `now`.
    pub fn slots(&self, now: SimTime, scenario: &Scenario) -> u32 {
        if self.state_at(now, scenario) != MachineState::Active {
            return 0;
        }
        let slots = scenario
            .fleet
            .machine
            .get(&self.name)
            .and_then(|o| o.workers)
            .unwrap_or(self.row_slots);
        if !self.cloud {
            return slots;
        }
        match scenario.fleet.cloud {
            Cloud::Mode(CloudMode::Off) => 0,
            Cloud::Sessions(n) => {
                if self.first_cloud {
                    n
                } else {
                    0
                }
            }
            Cloud::Mode(CloudMode::Snapshot) => {
                let (first, last) = self.span;
                let open = first.is_none_or(|f| f <= now) && last.is_none_or(|l| now <= l);
                if open { slots } else { 0 }
            }
        }
    }
}

fn parse_state(text: &str) -> MachineState {
    match text {
        "checks-only" => MachineState::ChecksOnly,
        "off" => MachineState::Off,
        _ => MachineState::Active,
    }
}

fn ticket_id(id: TicketId) -> ids::TicketId {
    ids::TicketId::new(format!("T{}", id.0)).expect("T and digits is a ticket ID")
}

fn from_ticket_id(id: &ids::TicketId) -> TicketId {
    TicketId(id.as_str()[1..].parse().expect("made by ticket_id"))
}

fn slot_id(slot: usize) -> ids::SessionId {
    ids::SessionId::new(format!("slot-{slot}")).expect("a token")
}

/// The group a ticket shares workers in.
fn group(epic: Option<&str>, epics: &BTreeMap<String, usize>) -> Group {
    epic.and_then(|e| epics.get(e)).map_or(Group::General, |i| {
        shares::group_of(&[(
            ids::TicketId::new(format!("E{i}")).expect("E and digits is a ticket ID"),
            None,
        )])
    })
}

/// What dispatch needs of a run's tickets and epics.
pub(super) struct Offer<'a> {
    pub book: &'a Book,
    pub state: &'a State,
    pub now: SimTime,
}

impl Offer<'_> {
    /// Whether `ticket` may be offered now: ready, with a trace left to replay, and not a
    /// landing saved when the freeze refused it while the freeze still refuses it.
    pub fn offerable(&self, ticket: TicketId) -> bool {
        self.state
            .tickets
            .get(&ticket)
            .is_some_and(|t| t.status == TicketStatus::Ready)
            && self.book.has_trace(ticket)
            && (!self.book.finished(ticket) || self.state.landing_allowed(ticket))
    }

    /// The ticket's own allocation: the snapshot's, else the one its priority stands for.
    fn own_allocation(&self, ticket: TicketId) -> Option<u32> {
        let priority = u8::try_from(self.state.tickets[&ticket].priority.clamp(0, 4)).unwrap_or(2);
        self.book
            .info(ticket)
            .and_then(|i| i.allocation)
            .or_else(|| shares::legacy_priority(priority))
    }

    /// The weight of the ticket's epic, when it is in an epic that has one.
    fn epic_weight(&self, ticket: TicketId) -> Option<u32> {
        let epic = self.state.tickets[&ticket].epic.as_deref()?;
        self.book
            .allocation(*self.book.epics().get(epic)?, self.now)
    }

    fn urgent_outside_epics(&self, ticket: TicketId) -> bool {
        self.own_allocation(ticket).is_some_and(shares::urgent)
            && self.epic_weight(ticket).is_none()
    }

    /// How many more urgent tickets may go ahead of the groups' shares now.
    fn urgent_ahead(&self) -> u32 {
        let held = self
            .state
            .sessions
            .values()
            .filter(|s| self.urgent_outside_epics(s.ticket))
            .count();
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        shares::urgent_ahead(count(held), count(self.state.sessions.len()))
    }

    fn ready_ticket(&self, ticket: TicketId, ahead: u32) -> ReadyTicket {
        let sim = &self.state.tickets[&ticket];
        let info = self.book.info(ticket);
        let filed = self.state.filed.get(&ticket).copied();
        let regression = filed == Some(FiledKind::Regression)
            || self.state.regressions.iter().any(|r| r.ticket == ticket)
            || info.is_some_and(|i| i.regression);
        let mut labels = info.map_or_default(|i| i.labels.clone());
        if matches!(filed, Some(FiledKind::Justiciar | FiledKind::MasterMover)) {
            labels.push(dispatch::JUSTICIAR.to_owned());
        }
        let own = self.own_allocation(ticket);
        let created = info.map_or(self.now, |i| i.created).timestamp();
        ReadyTicket {
            id: ticket_id(ticket),
            kind: if regression {
                TicketKind::Regression
            } else {
                TicketKind::Ordinary
            },
            holds_tip: false,
            repairs_train: false,
            top_epic_p0: false,
            baseline_verification: false,
            nightly_audit: false,
            saved_work: if self.book.finished(ticket) {
                SavedWork::Finished
            } else {
                SavedWork::None
            },
            epic: group(sim.epic.as_deref(), self.book.epics()),
            allocation: own.unwrap_or(shares::DEFAULT_TICKET_ALLOCATION),
            inherited_weight: own.is_none().then(|| {
                self.epic_weight(ticket)
                    .unwrap_or(shares::DEFAULT_GENERAL_ALLOCATION)
            }),
            ahead_since: (ahead > 0 && self.urgent_outside_epics(ticket)).then_some(created),
            chain: info.map_or(0, |i| i.chain),
            created_at: created,
            labels,
            expected_cores: 0.0,
            needs_build_slot: false,
            families: Vec::new(),
            explicit_families: false,
            files: info.map_or_default(|i| i.files.clone()),
            saved_files: Vec::new(),
            saving: None,
            pins: Pins::default(),
            needs_os: None,
            needs: Vec::new(),
            batch: false,
        }
    }

    /// Every offerable ticket, in ticket order. No ticket keeps a `tier:` label the simulated
    /// workers could lack: every worker suits every ticket.
    pub fn ready(&self) -> Vec<ReadyTicket> {
        let ahead = self.urgent_ahead();
        self.state
            .tickets
            .keys()
            .filter(|t| self.offerable(**t))
            .map(|t| {
                let mut ready = self.ready_ticket(*t, ahead);
                ready.labels.retain(|l| !l.starts_with("tier:"));
                ready
            })
            .collect()
    }

    /// The groups in the order shares give them the next worker.
    fn epic_order(&self, ready: &[ReadyTicket]) -> Vec<Group> {
        let mut demand: BTreeMap<Group, (u32, u32)> = BTreeMap::new();
        for t in ready {
            demand.entry(t.epic.clone()).or_default().0 += 1;
        }
        for session in self.state.sessions.values() {
            let epic = self.state.tickets[&session.ticket].epic.as_deref();
            demand.entry(group(epic, self.book.epics())).or_default().1 += 1;
        }
        let epics: Vec<EpicDemand> = demand
            .into_iter()
            .map(|(epic, (ready, held))| EpicDemand {
                allocation: match &epic {
                    Group::Epic(id) => id.as_str()[1..]
                        .parse()
                        .ok()
                        .and_then(|i| self.book.allocation(i, self.now)),
                    _ => None,
                },
                epic,
                max_workers: None,
                ready,
                held,
            })
            .collect();
        shares::epic_order(&epics)
    }

    /// The ticket `seat` takes next and the free slot that gets it, of `free` slots each with
    /// its last ticket's files, among `ready` ([`Offer::ready`], which the caller keeps until a
    /// claim changes it, since a dispatch asks for every machine in turn).
    pub fn next(
        &self,
        seat: &Seat,
        free: &[(usize, Vec<String>)],
        ready: &[ReadyTicket],
    ) -> Option<(TicketId, usize)> {
        if free.is_empty() || ready.is_empty() {
            return None;
        }
        let epic_order = self.epic_order(ready);
        let machine = MachineFree {
            machine: ids::MachineId::new(format!("m{}", seat.id.0)).expect("a token"),
            os: seat.os,
            idle_workers: free
                .iter()
                .map(|(slot, _)| IdleWorker {
                    session: slot_id(*slot),
                    app: "sim".to_owned(),
                    models: Vec::new(),
                    model_ids: BTreeMap::new(),
                    default_model: None,
                })
                .collect(),
            free_ticket_trees: u32::try_from(free.len()).unwrap_or(u32::MAX),
            free_cores: f64::from(u32::MAX),
            admit_cores: None,
            pressure: None,
            families: Vec::new(),
            name: Some(seat.name.clone()),
            justiciar_only: false,
            master_only: false,
            explain: false,
            room: None,
            offers: None,
            cloud: false,
            refuse_paths: Vec::new(),
        };
        let last_files: Vec<(ids::SessionId, Vec<String>)> = free
            .iter()
            .map(|(slot, files)| (slot_id(*slot), files.clone()))
            .collect();
        dispatch::next_ticket_with(&machine, ready, &epic_order, None, |ticket| {
            dispatch::pick_worker(&machine, ticket, &last_files, |_| true).map(|session| {
                let slot: usize = session.as_str()["slot-".len()..]
                    .parse()
                    .expect("made by slot_id");
                (from_ticket_id(&ticket.id), slot)
            })
        })
    }
}
