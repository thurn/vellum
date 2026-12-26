//! The weights that epic queues ([`ignite_core::epic_queue`]) give their epics now, worked out
//! from the fleet settings and the state of each epic whenever they are read.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use rusqlite::{Connection, OptionalExtension, Transaction};

use ignite_core::allocation::{InForce, Source, TEMPORARY_KEY, Temporary};
use ignite_core::epic_queue::{Place, QueueMember};
use ignite_core::fleet::FleetSettings;
use ignite_core::ids::TicketId;
use ignite_core::protocol::tickets::{BatchRequest, Operation, Ticket, TicketFields, TicketType};
use ignite_core::time::Timestamp;

use super::batch::{self, BatchOutcome};
use super::fleet_settings;
use crate::{Result, StoreError};

/// An epic in a queue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub queue: String,
    /// Its place among the active ones, or `None` while it takes none.
    pub place: Option<Place>,
    /// Whether a temporary allocation of its own replaces the weight of its place.
    pub temporary: bool,
}

impl Member {
    /// The weight the queue gives it now.
    fn weight(&self) -> Option<u32> {
        self.place
            .filter(|_| !self.temporary)
            .map(|place| place.weight)
    }
}

/// Every queue member, and with it the weight that applies in place of the epic's own.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Weights {
    members: HashMap<TicketId, Member>,
}

impl Weights {
    pub fn load(conn: &Connection) -> Result<Self> {
        Self::of(conn, &fleet_settings::settings(conn)?)
    }

    pub fn of(conn: &Connection, settings: &FleetSettings) -> Result<Self> {
        let mut members = HashMap::new();
        for (name, queue) in settings.queues.iter().flatten() {
            let mut active = BTreeSet::new();
            let mut temporary = BTreeSet::new();
            for epic in queue.members() {
                let Some(state) = State::read(conn, epic)? else {
                    continue;
                };
                if state.idle().is_none() {
                    active.insert(epic.clone());
                }
                if state.temporary {
                    temporary.insert(epic.clone());
                }
            }
            let places: BTreeMap<&TicketId, Place> = queue
                .weights(|epic| active.contains(epic))
                .into_iter()
                .collect();
            members.extend(queue.members().map(|epic| {
                let member = Member {
                    queue: name.clone(),
                    place: places.get(epic).copied(),
                    temporary: temporary.contains(epic),
                };
                (epic.clone(), member)
            }));
        }
        Ok(Self { members })
    }

    pub fn member(&self, epic: &TicketId) -> Option<&Member> {
        self.members.get(epic)
    }

    /// The weight of workers in force for `epic`, whose own is `own`: the one its place in a
    /// queue gives it, when it has a place and no temporary allocation, and otherwise its own.
    pub fn in_force(&self, epic: &TicketId, own: Option<u32>) -> Option<u32> {
        self.members.get(epic).and_then(Member::weight).or(own)
    }

    /// The largest weight a queue gives an epic now.
    pub fn largest(&self) -> Option<u32> {
        self.members.values().filter_map(Member::weight).max()
    }
}

/// What a queue reads of one of its epics.
struct State {
    title: String,
    status: String,
    own: Option<u32>,
    temporary: bool,
}

impl State {
    fn read(conn: &Connection, epic: &TicketId) -> Result<Option<Self>> {
        Ok(conn
            .prepare_cached(&format!(
                "SELECT title, status, workers,
                        json_type(metadata, '$.{TEMPORARY_KEY}') IS NOT NULL
                 FROM tickets WHERE id = ?1"
            ))?
            .query_row([epic.as_str()], |row| {
                Ok(Self {
                    title: row.get(0)?,
                    status: row.get(1)?,
                    own: row.get(2)?,
                    temporary: row.get(3)?,
                })
            })
            .optional()?)
    }

    /// Why the epic takes no place, or `None` when it takes one.
    fn idle(&self) -> Option<&'static str> {
        match (self.status.as_str(), self.own) {
            ("closed", _) => Some("closed"),
            ("pending_approval", _) => Some("not released"),
            (_, Some(0)) => Some("parked"),
            _ => None,
        }
    }
}

/// Every queue's epics in order, for `ignite queue list`.
pub fn list(conn: &Connection, settings: &FleetSettings) -> Result<Vec<QueueMember>> {
    let weights = Weights::of(conn, settings)?;
    let mut list = Vec::new();
    for (name, queue) in settings.queues.iter().flatten() {
        for epic in queue.members() {
            let state = State::read(conn, epic)?;
            let place = weights.member(epic).and_then(|member| member.place);
            let temporary = state.as_ref().filter(|state| state.temporary);
            let weight = temporary.map_or(place.map(|place| place.weight), |state| state.own);
            let level = queue.is_level(epic).then_some("level with the first");
            list.push(QueueMember {
                queue: name.clone(),
                epic: epic.clone(),
                note: match &state {
                    Some(state) => state
                        .idle()
                        .or(state.temporary.then_some("temporary weight"))
                        .or(level)
                        .map(str::to_owned),
                    None => Some("no such ticket".to_owned()),
                },
                title: state.map(|state| state.title).unwrap_or_default(),
                place: place.map(|place| place.place),
                weight,
            });
        }
    }
    Ok(list)
}

/// The queue that holds `epic`, if one does.
pub fn queue_of(conn: &Connection, epic: &TicketId) -> Result<Option<String>> {
    Ok(fleet_settings::settings(conn)?
        .queues
        .into_iter()
        .flatten()
        .find(|(_, queue)| queue.contains(epic))
        .map(|(name, _)| name))
}

/// The weight in force for `ticket` and where it comes from, for `ignite ticket show` and the
/// Pool page. `None` for a ticket that is not an epic and has no temporary allocation.
pub fn in_force(weights: &Weights, ticket: &Ticket) -> Option<InForce> {
    let temporary: Option<Temporary> = ticket
        .metadata
        .get(TEMPORARY_KEY)
        .and_then(|value| serde_json::from_value(value.clone()).ok());
    let member = weights.member(&ticket.id);
    if let Some(temporary) = temporary {
        return Some(InForce {
            weight: ticket.allocation,
            source: Source::Temporary {
                until: temporary.until,
                restore: temporary.restore,
                queue: member.map(|member| member.queue.clone()),
            },
        });
    }
    if ticket.ticket_type != TicketType::Epic {
        return None;
    }
    Some(match member {
        Some(member) => InForce {
            weight: Some(member.weight().unwrap_or(0)),
            source: Source::Queue {
                queue: member.queue.clone(),
                place: member.place.map(|place| place.place),
            },
        },
        None => InForce {
            weight: ticket.workers,
            source: Source::Own,
        },
    })
}

fn members(settings: &FleetSettings) -> BTreeSet<TicketId> {
    settings
        .queues
        .iter()
        .flatten()
        .flat_map(|(_, queue)| queue.members().cloned())
        .collect()
}

/// Checks the epics that a settings write from `before` to `after` put in a queue.
pub(super) fn validate(
    conn: &Connection,
    before: &FleetSettings,
    after: &FleetSettings,
) -> Result<()> {
    for epic in members(after).difference(&members(before)) {
        let kind: Option<String> = conn
            .query_row(
                "SELECT type FROM tickets WHERE id = ?1",
                [epic.as_str()],
                |row| row.get(0),
            )
            .optional()?;
        if kind.as_deref() != Some("epic") {
            return Err(StoreError::Rejected(format!(
                "{epic} is not an epic, and a queue holds only epics"
            )));
        }
    }
    Ok(())
}

/// Moves the weight of each epic that a settings write put in a queue or took out of one. An
/// epic put in loses its own positive allocation, so that its place is the only source of its
/// weight. An epic taken out keeps the weight its place gave it, as its own, so that leaving a
/// queue does not stop its work.
pub(super) fn settle(
    transaction: &mut Transaction,
    before: (&FleetSettings, &Weights),
    after: &FleetSettings,
    actor: &str,
    now: Timestamp,
) -> Result<()> {
    let (was, is) = (members(before.0), members(after));
    let mut edits = Vec::new();
    for epic in is.difference(&was) {
        let state = State::read(transaction, epic)?;
        if state.is_some_and(|state| state.idle().is_none() && state.own.is_some()) {
            edits.push((epic, None));
        }
    }
    for epic in was.difference(&is) {
        if let Some(place) = before.1.member(epic).and_then(|member| member.place) {
            edits.push((epic, Some(place.weight)));
        }
    }
    if edits.is_empty() {
        return Ok(());
    }
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops: edits
            .into_iter()
            .map(|(epic, allocation)| Operation::Update {
                id: epic.to_string(),
                set: Some(TicketFields {
                    allocation: Some(allocation),
                    ..TicketFields::default()
                }),
                add_labels: Vec::new(),
                remove_labels: Vec::new(),
                set_meta: BTreeMap::new(),
                unset_meta: Vec::new(),
            })
            .collect(),
    };
    match batch::apply_in(transaction, &request, actor, "", now)? {
        BatchOutcome::Applied(_) => Ok(()),
        BatchOutcome::Conflict(conflict) => Err(StoreError::Invalid(format!(
            "changing the weights of queued epics: {conflict:?}"
        ))),
    }
}

/// Refuses a positive allocation for an epic whose queue already works its weight out.
pub(super) fn refuse_own_weight(conn: &Connection, epic: &TicketId) -> Result<()> {
    match queue_of(conn, epic)? {
        None => Ok(()),
        Some(queue) => Err(StoreError::Rejected(format!(
            "{epic} is in the queue `{queue}`, which works out its weight from its place. Move it \
             with `ignite queue add {queue} {epic} --before <epic>`, release it when it is parked \
             with `--allocation none`, give it a temporary weight with `--until`, or take it out with `ignite queue \
             remove {epic}`"
        ))),
    }
}
