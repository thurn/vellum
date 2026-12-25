//! The `tickets`, `allocations`, `edges` and `claims` tables, from the hub's `tickets`, `edges`,
//! `history` and `fleet_changes`.
//!
//! - A ticket is in the snapshot when it was created before the window's end and was not closed
//!   before the warm-up's start. Its labels, priority, type and estimate are as they are at
//!   extraction: the history does not keep them as they were. Its landed commits and files are
//!   kept only when it landed before the window's end.
//! - A ticket's epic is its topmost ancestor; a ticket with no parent has none.
//! - Edges are the dependencies that hold a ticket back (`blocks`, `conditional-blocks` and
//!   `waits-for`) between two tickets of the snapshot, as they are at extraction: the hub keeps
//!   no history of edges.
//! - An epic's allocation in force at the warm-up's start is the newest value its history set
//!   before then, or, with no change before then, the value the first later change replaced, or
//!   else its allocation now. Older tickets kept the weight in `workers`, which is read when a
//!   change sets no `allocation`. A cleared allocation is left out.
//! - A claim begins when the history sets `claimed_at` and ends when it clears it, closes the
//!   ticket or claims it again. Changes with one ticket and one time are taken together, since
//!   the hub writes a landing or a release as two rows. It ended `landed` when those changes
//!   land the ticket, `closed` when they close it otherwise, `stopped` when the fleet changes
//!   record that its session was stopped on that ticket, and `released` otherwise. A claim still
//!   held at the window's end has no end and reads `open`.

use std::collections::{BTreeMap, BTreeSet};

use ignite_core::admission::area_of;
use ignite_core::time::Timestamp;
use rusqlite::params;
use serde_json::Value;

use ignite_core::allocation::TEMPORARY_KEY;
use ignite_core::epic_queue::EpicQueue;
use ignite_core::ids::TicketId;

use crate::snapshot::{Allocation, Claim, Edge, SnapshotError, Ticket};

use super::classify::{Classifier, Landed};
use super::fleet::Queues;
use super::{Source, before, time};

/// A ticket as the hub holds it now, without its text.
pub(super) struct HubTicket {
    pub id: String,
    pub parent: Option<String>,
    pub kind: String,
    pub labels: Vec<String>,
    pub priority: i64,
    pub created: Timestamp,
    pub closed: Option<Timestamp>,
    pub estimate: Option<f64>,
    pub landed_at: Option<String>,
    /// Commits and files of the `landed` column; its note is not kept.
    pub commits: Vec<String>,
    pub files: Vec<String>,
    pub allocation: Option<f64>,
    pub status: String,
    /// Whether it has a temporary allocation, which replaces the weight of its queue place.
    pub temporary: bool,
}

/// Every ticket by id.
pub(super) type All = BTreeMap<String, HubTicket>;

pub(super) fn read(src: &Source<'_>) -> Result<All, SnapshotError> {
    let rows = src.all(
        "SELECT id, parent, type, labels, priority, created_at, closed_at, estimate_minutes,
                landed_at, json_extract(landed, '$.commits'), json_extract(landed, '$.files'),
                COALESCE(allocation, workers), status,
                json_type(metadata, ?1) IS NOT NULL
         FROM tickets",
        [format!("$.{TEMPORARY_KEY}")],
        |r| {
            Ok((
                [
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                ],
                r.get::<_, Option<String>>(1)?,
                r.get::<_, i64>(4)?,
                [r.get::<_, String>(5)?],
                [
                    r.get::<_, Option<String>>(6)?,
                    r.get::<_, Option<String>>(8)?,
                    r.get::<_, Option<String>>(9)?,
                    r.get::<_, Option<String>>(10)?,
                ],
                r.get::<_, Option<f64>>(7)?,
                r.get::<_, Option<f64>>(11)?,
                (r.get::<_, String>(12)?, r.get::<_, bool>(13)?),
            ))
        },
    )?;
    let list = |text: Option<&str>| -> Result<Vec<String>, SnapshotError> {
        text.map_or(Ok(Vec::new()), |t| {
            serde_json::from_str(t).map_err(|e| SnapshotError(format!("tickets: {e}")))
        })
    };
    let mut all = All::new();
    for (
        [id, kind, labels],
        parent,
        priority,
        [created],
        [closed, landed_at, commits, files],
        estimate,
        allocation,
        (status, temporary),
    ) in rows
    {
        let ticket = HubTicket {
            parent,
            kind,
            labels: list(Some(&labels))?,
            priority,
            created: time(&created)?,
            closed: closed.as_deref().map(time).transpose()?,
            estimate,
            landed_at,
            commits: list(commits.as_deref())?,
            files: list(files.as_deref())?,
            allocation,
            status,
            temporary,
            id: id.clone(),
        };
        all.insert(id, ticket);
    }
    Ok(all)
}

/// `id`'s topmost ancestor, or `None` for a ticket with no parent.
fn epic(all: &All, id: &str) -> Option<String> {
    let mut current = all.get(id)?;
    let mut seen = BTreeSet::new();
    while let Some(parent) = current.parent.as_deref().and_then(|p| all.get(p)) {
        if !seen.insert(parent.id.as_str()) {
            break;
        }
        current = parent;
    }
    (current.id != id).then(|| current.id.clone())
}

pub(super) fn tickets(
    src: &Source<'_>,
    all: &All,
    classifier: &Classifier<'_>,
    landed: &BTreeMap<String, Landed>,
) -> Result<Vec<Ticket>, SnapshotError> {
    let (warm, to) = (src.args.warmup_from, src.args.to);
    let mut out = Vec::new();
    for t in all.values() {
        if t.created >= to || t.closed.is_some_and(|c| c < warm) {
            continue;
        }
        let did_land = before(t.landed_at.as_deref(), to)?.is_some();
        let (commits, files) = if did_land {
            (t.commits.clone(), t.files.clone())
        } else {
            (Vec::new(), Vec::new())
        };
        let landings: Vec<Landed> = commits
            .iter()
            .map(|sha| {
                landed.get(sha).cloned().unwrap_or_else(|| Landed {
                    subject: String::new(),
                    files: files.clone(),
                })
            })
            .collect();
        let areas: BTreeSet<String> = files.iter().map(|f| area_of(f, &[])).collect();
        out.push(Ticket {
            id: t.id.clone(),
            parent: t.parent.clone(),
            epic: epic(all, &t.id),
            labels: t.labels.clone(),
            priority: t.priority,
            kind: t.kind.clone(),
            created: t.created,
            closed: t.closed.filter(|&c| c < to),
            estimate_minutes: t.estimate,
            allocation: t.allocation,
            product: classifier.is_product(&t.labels, &landings),
            commits,
            files,
            areas: areas.into_iter().collect(),
        });
    }
    Ok(out)
}

pub(super) fn edges(src: &Source<'_>, tickets: &[Ticket]) -> Result<Vec<Edge>, SnapshotError> {
    let ids: BTreeSet<&str> = tickets.iter().map(|t| t.id.as_str()).collect();
    let rows = src.all(
        "SELECT src, dst FROM edges
         WHERE kind IN ('blocks', 'conditional-blocks', 'waits-for') ORDER BY src, dst",
        [],
        |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
    )?;
    Ok(rows
        .into_iter()
        .filter(|(a, b)| ids.contains(a.as_str()) && ids.contains(b.as_str()))
        .map(|(ticket, depends_on)| Edge { ticket, depends_on })
        .collect())
}

/// The changes to one ticket at one time, taken together: each field's old and new value.
#[derive(Debug)]
pub(super) struct Change {
    pub ticket: String,
    pub at: Timestamp,
    pub fields: BTreeMap<&'static str, (Value, Value)>,
}

impl Change {
    /// The value `field` was set to, unless it was cleared.
    fn set_to(&self, field: &str) -> Option<&Value> {
        self.fields
            .get(field)
            .map(|(_, new)| new)
            .filter(|v| !v.is_null())
    }

    fn text(&self, field: &str) -> Option<String> {
        self.set_to(field)
            .and_then(Value::as_str)
            .map(str::to_owned)
    }
}

/// The [`Change`] field that says whether the ticket has a temporary allocation.
const TEMPORARY: &str = "temporary";

/// The fields of `history.change` the claims and allocations read, in column order.
const FIELDS: [&str; 8] = [
    "claimed_at",
    "status",
    "machine",
    "provider",
    "session",
    "assignee",
    "allocation",
    "workers",
];

/// Every change before the window's end to the tickets `ids` that touches a field of
/// [`FIELDS`] or a temporary allocation, or lands the ticket, grouped by ticket and time, in
/// order.
pub(super) fn history(
    src: &Source<'_>,
    ids: &BTreeSet<&str>,
) -> Result<Vec<Change>, SnapshotError> {
    let (_, to) = src.bounds();
    let columns: Vec<String> = FIELDS
        .iter()
        .map(|f| format!("CASE WHEN json_type(change, '$.{f}') = 'array' THEN json_extract(change, '$.{f}') END"))
        .collect();
    let sql = format!(
        "SELECT ticket, at, json_type(change, '$.landed[1]') = 'object', {},
                json_type(change, '$.metadata[0].{TEMPORARY_KEY}'),
                json_type(change, '$.metadata[1].{TEMPORARY_KEY}')
         FROM history WHERE at < ?1 ORDER BY ticket, seq",
        columns.join(", ")
    );
    let rows = src.all(&sql, params![to], |r| {
        let mut values = Vec::with_capacity(FIELDS.len());
        for i in 0..FIELDS.len() {
            values.push(r.get::<_, Option<String>>(i + 3)?);
        }
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, Option<bool>>(2)?.unwrap_or(false),
            values,
            // The JSON type of the old and new value, `null` for none, when the change has one.
            r.get::<_, Option<String>>(FIELDS.len() + 3)?
                .zip(r.get::<_, Option<String>>(FIELDS.len() + 4)?),
        ))
    })?;
    let mut out: Vec<Change> = Vec::new();
    for (ticket, at, lands, values, temporary) in rows {
        let untouched = !lands && temporary.is_none() && values.iter().all(Option::is_none);
        if !ids.contains(ticket.as_str()) || untouched {
            continue;
        }
        let at = time(&at)?;
        if out.last().is_none_or(|c| c.ticket != ticket || c.at != at) {
            out.push(Change {
                ticket,
                at,
                fields: BTreeMap::new(),
            });
        }
        let change = out.last_mut().expect("pushed above");
        if lands {
            change
                .fields
                .insert("landed", (Value::Null, Value::Bool(true)));
        }
        if let Some((old, new)) = temporary {
            let has = |kind: String| Value::Bool(kind != "null");
            change.fields.insert(TEMPORARY, (has(old), has(new)));
        }
        for (field, value) in FIELDS.iter().zip(values) {
            let Some(text) = value else { continue };
            let pair: Value = serde_json::from_str(&text)
                .map_err(|e| SnapshotError(format!("history.{field}: {e}")))?;
            if let Value::Array(mut both) = pair
                && both.len() == 2
            {
                let new = both.pop().expect("two");
                let old = both.pop().expect("two");
                change.fields.insert(field, (old, new));
            }
        }
    }
    Ok(out)
}

/// The values one field of one ticket has had, from its changes.
struct Field<'a> {
    changes: Vec<(Timestamp, &'a Value, &'a Value)>,
    /// The value now, for a ticket whose history never changed the field.
    now: Value,
}

impl<'a> Field<'a> {
    fn of(changes: &[&'a Change], names: &[&str], now: Value) -> Self {
        let changes = changes
            .iter()
            .filter_map(|c| {
                let (old, new) = names.iter().find_map(|&n| c.fields.get(n))?;
                Some((c.at, old, new))
            })
            .collect();
        Self { changes, now }
    }

    fn at(&self, at: Timestamp) -> &Value {
        match self.changes.iter().rev().find(|(when, ..)| *when <= at) {
            Some((.., new)) => new,
            None => self.changes.first().map_or(&self.now, |(_, old, _)| *old),
        }
    }
}

/// What a queue reads of one ticket over the window.
struct Member<'a> {
    created: Timestamp,
    status: Field<'a>,
    allocation: Field<'a>,
    temporary: Field<'a>,
}

impl<'a> Member<'a> {
    fn new(src: &Source<'_>, t: &HubTicket, changes: &[&'a Change]) -> Self {
        // A ticket first closed after the window was still open in it.
        let status = if t.closed.is_some_and(|c| c >= src.args.to) {
            "open"
        } else {
            &t.status
        };
        Self {
            created: t.created,
            status: Field::of(changes, &["status"], status.into()),
            allocation: Field::of(changes, &["allocation", "workers"], t.allocation.into()),
            temporary: Field::of(changes, &[TEMPORARY], t.temporary.into()),
        }
    }

    /// Whether it takes a place in a queue, as `ignite_store`'s `epic_queues::Weights` says: a
    /// closed, parked or unreleased epic takes none.
    fn active(&self, at: Timestamp) -> bool {
        self.created <= at
            && !matches!(
                self.status.at(at).as_str(),
                Some("closed" | "pending_approval")
            )
            && self.allocation.at(at).as_f64() != Some(0.0)
    }

    /// Every time it may start or stop taking a place, or change its own allocation.
    fn moments(&self) -> impl Iterator<Item = Timestamp> + '_ {
        [&self.status, &self.allocation, &self.temporary]
            .into_iter()
            .flat_map(|f| f.changes.iter().map(|&(at, ..)| at))
            .chain([self.created])
    }
}

/// The weights the queues give their epics at `at`.
fn queued(
    queues: &Queues,
    members: &BTreeMap<&str, Member<'_>>,
    at: Timestamp,
) -> BTreeMap<String, u32> {
    let mut weights = BTreeMap::new();
    let Some((_, in_force)) = queues.iter().rev().find(|(when, _)| *when <= at) else {
        return weights;
    };
    for queue in in_force.values() {
        let places = queue.weights(|e| members.get(e.as_str()).is_some_and(|m| m.active(at)));
        for (epic, place) in places {
            let temporary = members[epic.as_str()].temporary.at(at).as_bool();
            if temporary != Some(true) {
                weights.insert(epic.as_str().to_owned(), place.weight);
            }
        }
    }
    weights
}

/// Every epic in any of the queues the window saw.
pub(super) fn queue_members(queues: &Queues) -> BTreeSet<&str> {
    queues
        .iter()
        .flat_map(|(_, named)| named.values())
        .flat_map(EpicQueue::members)
        .map(TicketId::as_str)
        .collect()
}

/// The allocation in force for each epic of the snapshot's tickets: the weight of its place in
/// a queue while it has one, and otherwise its own.
pub(super) fn allocations(
    src: &Source<'_>,
    all: &All,
    tickets: &[Ticket],
    queues: &Queues,
    changes: &[Change],
) -> Vec<Allocation> {
    let warm = src.args.warmup_from;
    let epics: BTreeSet<&str> = tickets.iter().filter_map(|t| t.epic.as_deref()).collect();
    let mut by_ticket: BTreeMap<&str, Vec<&Change>> = BTreeMap::new();
    for change in changes {
        by_ticket.entry(&change.ticket).or_default().push(change);
    }
    let members: BTreeMap<&str, Member<'_>> = queue_members(queues)
        .into_iter()
        .chain(epics.iter().copied())
        .filter_map(|id| {
            let mine = by_ticket.get(id).map_or(&[][..], Vec::as_slice);
            Some((id, Member::new(src, all.get(id)?, mine)))
        })
        .collect();
    let moments: BTreeSet<Timestamp> = members
        .values()
        .flat_map(Member::moments)
        .chain(queues.iter().map(|(at, _)| *at))
        .filter(|&at| at > warm && at < src.args.to)
        .chain([warm])
        .collect();
    let weights: Vec<(Timestamp, BTreeMap<String, u32>)> = moments
        .into_iter()
        .map(|at| (at, queued(queues, &members, at)))
        .collect();
    let mut out = Vec::new();
    for epic in epics {
        let Some(member) = members.get(epic) else {
            continue;
        };
        let mut last = None;
        for (at, queued) in &weights {
            let now = queued
                .get(epic)
                .map(|&w| f64::from(w))
                .or_else(|| member.allocation.at(*at).as_f64());
            if now != last {
                last = now;
                out.push(Allocation {
                    epic: epic.to_owned(),
                    at: *at,
                    allocation: now.unwrap_or(Allocation::NONE),
                });
            }
        }
    }
    out
}

/// The (session, ticket) pairs the fleet changes record as stopped.
fn stopped(src: &Source<'_>) -> Result<BTreeSet<(String, String)>, SnapshotError> {
    let summaries = src.all(
        "SELECT summary FROM fleet_changes WHERE summary LIKE '%stopped % on %'",
        [],
        |r| r.get::<_, String>(0),
    )?;
    let mut pairs = BTreeSet::new();
    for summary in summaries {
        let Some((_, rest)) = summary.split_once("stopped ") else {
            continue;
        };
        let Some((session, rest)) = rest.split_once(" on ") else {
            continue;
        };
        let ticket = rest
            .split([',', ';', ' '])
            .next()
            .unwrap_or_default()
            .to_owned();
        pairs.insert((session.to_owned(), ticket));
    }
    Ok(pairs)
}

pub(super) fn claims(src: &Source<'_>, changes: &[Change]) -> Result<Vec<Claim>, SnapshotError> {
    let stopped = stopped(src)?;
    let warm = src.args.warmup_from;
    let mut out = Vec::new();
    let mut open: Option<Claim> = None;
    let finish = |claim: Claim, out: &mut Vec<Claim>| {
        if claim.ended.is_none_or(|e| e >= warm) {
            out.push(claim);
        }
    };
    for (i, change) in changes.iter().enumerate() {
        if i > 0
            && changes[i - 1].ticket != change.ticket
            && let Some(claim) = open.take()
        {
            finish(claim, &mut out);
        }
        let claimed = change.text("claimed_at");
        let cleared = change.fields.contains_key("claimed_at") && claimed.is_none();
        let closed = change.text("status").as_deref() == Some("closed");
        if let Some(mut claim) = open.take() {
            if claimed.is_some() || cleared || closed {
                let how = if change.fields.contains_key("landed") {
                    "landed"
                } else if closed {
                    "closed"
                } else if stopped.contains(&(claim.session.clone(), claim.ticket.clone())) {
                    "stopped"
                } else {
                    "released"
                };
                how.clone_into(&mut claim.how);
                claim.ended = Some(change.at);
                finish(claim, &mut out);
            } else {
                fill(&mut claim, change, src);
                open = Some(claim);
            }
        }
        if let Some(claimed) = claimed {
            let mut claim = Claim {
                ticket: change.ticket.clone(),
                session: String::new(),
                machine: String::new(),
                provider: String::new(),
                claimed: time(&claimed)?,
                ended: None,
                how: "open".to_owned(),
            };
            fill(&mut claim, change, src);
            open = Some(claim);
        }
    }
    if let Some(claim) = open {
        finish(claim, &mut out);
    }
    Ok(out)
}

/// Fills what `claim` does not know yet from `change`.
fn fill(claim: &mut Claim, change: &Change, src: &Source<'_>) {
    if claim.session.is_empty() {
        claim.session = change
            .text("session")
            .or_else(|| change.text("assignee"))
            .unwrap_or_default();
    }
    if claim.machine.is_empty() {
        claim.machine = change
            .text("machine")
            .map(|m| src.name(&m))
            .unwrap_or_default();
    }
    if claim.provider.is_empty() {
        claim.provider = change.text("provider").unwrap_or_default();
    }
}
