//! Loading the tickets a report may match: every ticket with its signature, or the open
//! exploration tickets, and reopening a matching ticket for a returning fault.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, params};
use serde_json::Value;

use ignite_core::pins::{from_labels, machine_label};
use ignite_core::protocol::tickets::{Operation, Status, TicketFields};
use ignite_core::time::Timestamp;
use ignite_store::hub::tickets;
use ignite_store::{Result, StoreError};

use super::broken_build::ERRORS_KEY;
use super::{
    AUTO_CLOSED_KEY, Author, BLOCKED_TIPS_KEY, CHECKS_KEY, CLEARED_SINCE_KEY, FILERS_KEY, Filing,
    PENDING_EXPLORATION_LIMIT, RETURNS_KEY, SIGHTINGS_KEPT, SIGHTINGS_KEY, SIGNATURE_KEY,
    STATUS_BEFORE_KEY, UPKEEP, new_blocked_tips, new_wait_scope, sighting_meta, strings,
};
use crate::upkeep::clearing::{CLEAR_DEFERRED_KEY, NOTED_KEY};
use crate::upkeep::clearing_kinds::{BUILD_FAILED_CATEGORY, settle_until};

/// A ticket a report may land on, with the sightings it already holds.
pub(in crate::upkeep) struct Match {
    pub(super) id: String,
    pub(super) closed: bool,
    /// When the ticket was closed, by anyone; `None` while it is not closed.
    pub(super) closed_at: Option<Timestamp>,
    pub(super) pending: bool,
    /// Neither claimed (`in_progress`) nor closed: `pending_approval` or `open`.
    pub(super) unclaimed: bool,
    pub(super) created_by: String,
    pub(super) labels: Vec<String>,
    pub(super) sightings: Vec<String>,
    pub(super) metadata: BTreeMap<String, Value>,
}

impl Match {
    pub(in crate::upkeep) fn id(&self) -> &str {
        &self.id
    }

    pub(in crate::upkeep) fn labels(&self) -> &[String] {
        &self.labels
    }

    /// Whether an exploration ticket takes no more findings.
    pub(super) fn full(&self) -> bool {
        self.sightings.len() >= SIGHTINGS_KEPT
    }

    /// Upkeep must carry forward a declared fleet requirement when it reuses a repair.
    pub(super) fn new_fleet_need(&self, filing: &Filing) -> Option<String> {
        let label = "needs:fleet";
        let labels = filing.fields.labels.as_deref().unwrap_or_default();
        (labels.iter().any(|item| item == label) && !self.labels.iter().any(|item| item == label))
            .then(|| label.to_owned())
    }

    /// Updates routing for an already recorded sighting without adding another comment.
    pub(super) fn refresh_fleet_need(&self, filing: &Filing) -> Option<Operation> {
        Some(Operation::Update {
            id: self.id.clone(),
            set: None,
            add_labels: vec![self.new_fleet_need(filing)?],
            remove_labels: Vec::new(),
            set_meta: BTreeMap::new(),
            unset_meta: Vec::new(),
        })
    }
}

/// The ticket that already holds this evidence, when the report changes nothing. A ticket that
/// upkeep closed after its fault cleared does not count. Reports can use the same evidence
/// when a lasting fault returns, such as an epic becoming stuck again. New routing or wait
/// requirements on the open ticket still need to be recorded for dispatch.
pub(super) fn known<'a>(
    matches: &'a [Match],
    live: Option<&'a Match>,
    filing: &Filing,
) -> Option<&'a Match> {
    if live.is_some_and(|open| {
        new_blocked_tips(open, filing).is_some()
            || new_wait_scope(open, filing).is_some()
            || open.new_fleet_need(filing).is_some()
    }) {
        return None;
    }
    let holds = |ticket: &&Match| {
        ticket.sightings.contains(&filing.evidence)
            && !(ticket.closed && ticket.metadata.contains_key(AUTO_CLOSED_KEY))
    };
    live.filter(holds).or_else(|| matches.iter().find(holds))
}

/// Every ticket with this signature, open or closed, newest first. Closed tickets are loaded
/// with their sightings so that evidence a closed ticket already holds is never filed again.
/// The `tickets_signature` index serves the lookup, which runs on every report.
pub(super) fn matching(conn: &Connection, key: &str) -> Result<Vec<Match>> {
    load_matches(
        conn,
        "json_extract(metadata, '$.ignite_signature') = ?1",
        key,
    )
}

/// The open ticket filed under the signature `key`, if there is one.
pub(in crate::upkeep) fn open_match(conn: &Connection, key: &str) -> Result<Option<Match>> {
    Ok(matching(conn, key)?
        .into_iter()
        .find(|ticket| !ticket.closed))
}

/// The open broken-build ticket whose compiler errors include all of `errors`.
pub(super) fn open_holding_errors(
    conn: &Connection,
    errors: &BTreeSet<String>,
) -> Result<Option<Match>> {
    let tickets = load_matches(
        conn,
        "json_extract(metadata, '$.ignite_fault.category') = ?1",
        BUILD_FAILED_CATEGORY,
    )?;
    Ok(tickets.into_iter().find(|ticket| {
        let held: BTreeSet<String> = strings(&ticket.metadata, ERRORS_KEY).into_iter().collect();
        !ticket.closed && errors.is_subset(&held)
    }))
}

/// The evidence to file for a fault that lasts, such as an overdue sweep, whose own evidence
/// (`base`) stays the same until the fault ends. `None` means file nothing yet.
///
/// [`known`] treats evidence that a ticket closed by a worker or person already holds as known,
/// so a fault that outlives a fix claimed by a worker would otherwise go silent for good. Once
/// the newest ticket under `key` has been closed for `grace_s` while it holds this fault,
/// the evidence gains a return count (`<base> (returned <n>)`) that no ticket holds yet, so filing reopens it or files a new one. Until then nothing is filed, which gives the
/// worker's fix time to work. While the ticket is open, the evidence is the one it holds, so
/// a lasting fault adds no comment on each pass. A ticket upkeep closed as cleared reopens
/// with the evidence it holds, as before.
pub(in crate::upkeep) fn lasting_evidence(
    conn: &Connection,
    key: &str,
    base: &str,
    grace_s: f64,
    now: Timestamp,
) -> Result<Option<String>> {
    let returned = format!("{base} (returned ");
    let ours = |seen: &&String| *seen == base || seen.starts_with(&returned);
    let tickets = matching(conn, key)?;
    let Some(newest) = tickets.first() else {
        return Ok(Some(base.to_owned()));
    };
    let held = newest.sightings.iter().rev().find(ours).cloned();
    let Some(held) = held else {
        return Ok(Some(base.to_owned()));
    };
    if !newest.closed || newest.metadata.contains_key(AUTO_CLOSED_KEY) {
        return Ok(Some(held));
    }
    if newest
        .closed_at
        .is_some_and(|at| now.seconds_since(at) < grace_s)
    {
        return Ok(None);
    }
    // Every ticket under `key`, open or closed, counts toward the number, since evidence any
    // of them holds is known.
    let returns = tickets
        .iter()
        .flat_map(|ticket| &ticket.sightings)
        .filter_map(|seen| {
            seen.strip_prefix(&returned)?
                .strip_suffix(')')?
                .parse()
                .ok()
        })
        .max()
        .unwrap_or(0_u64);
    Ok(Some(format!("{base} (returned {})", returns + 1)))
}

/// Released tickets only participate in retry detection. Their scope stays fixed after approval.
pub(super) fn exploration_matches(conn: &Connection) -> Result<Vec<Match>> {
    load_matches(
        conn,
        "status != 'closed' AND json_extract(metadata, '$.ignite_fault.category') = ?1",
        "found",
    )
}

/// Older exploration tickets stored the replay and commit without the diagnostic signature.
pub(super) fn saw_exploration(ticket: &Match, evidence: &str, key: &str) -> bool {
    let legacy = evidence.split_once(':').map(|(_, replay)| replay);
    let same_fault = ticket.metadata.get(SIGNATURE_KEY).and_then(Value::as_str) == Some(key);
    ticket
        .sightings
        .iter()
        .any(|seen| seen == evidence || (same_fault && Some(seen.as_str()) == legacy))
}

/// Keep a family together while an unclaimed ticket (`pending_approval` or `open`) covers it.
/// Upkeep opens pending exploration tickets once their source has workers, so matching only
/// `pending_approval` would file a fresh ticket after every upkeep pass even while an unclaimed
/// ticket for the same family is still waiting. Once a worker claims a ticket (`in_progress`),
/// its scope stays fixed. When all slots are occupied, put a new family on the unclaimed ticket
/// with the fewest recorded sightings.
///
/// A full ticket ([`Match::full`]) is returned only for a family it covers, when no other
/// unclaimed ticket covers it: the family's worker has enough to start from. It counts for no
/// slot, so another family still gets a ticket. A family therefore has at most one full ticket.
pub(super) fn unclaimed_exploration<'a>(
    matches: &'a [Match],
    family_label: &str,
) -> Option<&'a Match> {
    let unclaimed = matches.iter().filter(|ticket| ticket.unclaimed);
    unclaimed
        .clone()
        .filter(|ticket| ticket.labels.iter().any(|label| label == family_label))
        .min_by_key(|ticket| ticket.full())
        .or_else(|| {
            let room = unclaimed.filter(|ticket| !ticket.full());
            (room.clone().count() >= PENDING_EXPLORATION_LIMIT)
                .then(|| room.min_by_key(|ticket| ticket.sightings.len()))
                .flatten()
        })
}

pub(super) fn load_matches(conn: &Connection, condition: &str, value: &str) -> Result<Vec<Match>> {
    let mut select = conn.prepare_cached(&format!(
        "SELECT id, status, labels, metadata, closed_at, created_by FROM tickets
         WHERE {condition}
         ORDER BY created_at DESC, id DESC"
    ))?;
    let rows = select
        .query_map(params![value], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, String>(5)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    rows.into_iter()
        .map(|(id, status, labels, metadata, closed_at, created_by)| {
            parse_match(id, &status, &labels, metadata, closed_at, created_by)
        })
        .collect()
}

/// Every open ticket carrying `label`, oldest first, paired with its title and body.
pub(in crate::upkeep) fn open_with_label(
    conn: &Connection,
    label: &str,
) -> Result<Vec<(Match, String, String)>> {
    let mut select = conn.prepare_cached(
        "SELECT id, status, labels, metadata, closed_at, created_by, title, body FROM tickets
         WHERE status != 'closed'
           AND EXISTS (SELECT 1 FROM json_each(labels) WHERE value = ?1)
         ORDER BY created_at ASC, id ASC",
    )?;
    let rows = select
        .query_map(params![label], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, Option<String>>(6)?,
                row.get::<_, Option<String>>(7)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    rows.into_iter()
        .map(
            |(id, status, labels, metadata, closed_at, created_by, title, body)| {
                Ok((
                    parse_match(id, &status, &labels, metadata, closed_at, created_by)?,
                    title.unwrap_or_default(),
                    body.unwrap_or_default(),
                ))
            },
        )
        .collect()
}

fn parse_match(
    id: String,
    status: &str,
    labels: &str,
    metadata: Option<String>,
    closed_at: Option<String>,
    created_by: String,
) -> Result<Match> {
    let labels = serde_json::from_str(labels)
        .map_err(|error| StoreError::Invalid(format!("labels of {id}: {error}")))?;
    let metadata: BTreeMap<String, Value> = match metadata {
        Some(json) => serde_json::from_str(&json)
            .map_err(|error| StoreError::Invalid(format!("metadata of {id}: {error}")))?,
        None => BTreeMap::new(),
    };
    let closed = status == "closed";
    let closed_at = match closed_at.filter(|_| closed) {
        Some(at) => Some(
            Timestamp::parse(&at)
                .map_err(|error| StoreError::Invalid(format!("closed_at of {id}: {error}")))?,
        ),
        None => None,
    };
    Ok(Match {
        closed,
        closed_at,
        pending: status == "pending_approval",
        unclaimed: matches!(status, "pending_approval" | "open"),
        created_by,
        id,
        labels,
        sightings: strings(&metadata, SIGHTINGS_KEY),
        metadata,
    })
}

/// Reopens a recently closed ticket with the new sighting as a comment. A ticket that upkeep
/// closed when its fault cleared goes back to the status it had. Any other ticket reopens
/// `open` for a released report and `pending_approval` for one that is not. Automatic machine
/// and OS restrictions are reconciled with the returning filing unless a non-automatic actor
/// changed them in the ticket's history.
pub(super) fn reopen(
    conn: &Connection,
    ticket: &Match,
    filing: &Filing,
    author: Author,
    origin: Option<&str>,
    now: Timestamp,
) -> Result<Vec<Operation>> {
    let body = filing.fields.body.clone().unwrap_or_default();
    let why = if ticket.metadata.contains_key(AUTO_CLOSED_KEY) {
        "The fault came back after Ignite closed this ticket as cleared, so Ignite reopened it."
    } else {
        "The fault came back with new evidence within a week of this ticket being closed, so \
         Ignite reopened it."
    };
    let mut meta = sighting_meta(ticket, filing, author, now);
    // A reopened ticket tracks the new occurrence's held checks and blocked tips rather than
    // carrying over cached checks or already-verified tips from the closed occurrence.
    let mut unset_meta = vec![
        AUTO_CLOSED_KEY.to_owned(),
        STATUS_BEFORE_KEY.to_owned(),
        CLEARED_SINCE_KEY.to_owned(),
        NOTED_KEY.to_owned(),
        CLEAR_DEFERRED_KEY.to_owned(),
    ];
    let checks = filing
        .fields
        .metadata
        .as_ref()
        .map_or_default(|fields_meta| strings(fields_meta, CHECKS_KEY));
    if checks.is_empty() {
        meta.remove(CHECKS_KEY);
        if ticket.metadata.contains_key(CHECKS_KEY) {
            unset_meta.push(CHECKS_KEY.to_owned());
        }
    } else {
        meta.insert(CHECKS_KEY.to_owned(), Value::from(checks));
    }
    let blocked_tips = filing
        .fields
        .metadata
        .as_ref()
        .map_or_default(|fields_meta| strings(fields_meta, BLOCKED_TIPS_KEY));
    if blocked_tips.is_empty() {
        meta.remove(BLOCKED_TIPS_KEY);
        if ticket.metadata.contains_key(BLOCKED_TIPS_KEY) {
            unset_meta.push(BLOCKED_TIPS_KEY.to_owned());
        }
    } else {
        meta.insert(BLOCKED_TIPS_KEY.to_owned(), Value::from(blocked_tips));
    }
    // A returning fault needs the same opportunity to clear as a new one.
    let defer_until = if filing.signature.category == BUILD_FAILED_CATEGORY {
        settle_until(filing, &mut meta, now).map(Some)
    } else if filing.signature.category == "incomplete" {
        filing.fields.defer_until
    } else {
        None
    };
    let returns = ticket
        .metadata
        .get(RETURNS_KEY)
        .and_then(Value::as_u64)
        .unwrap_or(0);
    meta.insert(RETURNS_KEY.to_owned(), Value::from(returns + 1));
    // Reopening makes a ticket `open`; one closed before a person released it goes back to
    // waiting for that release, unless the fault now holds `master` back. A ticket a person or
    // worker closed has no recorded status, and a report that is not released waits for a
    // person's release as a new ticket would.
    let status = match ticket.metadata.get(STATUS_BEFORE_KEY) {
        Some(value) => serde_json::from_value::<Status>(value.clone()).ok(),
        None => Some(Status::PendingApproval),
    }
    .filter(|status| *status != Status::Open)
    .filter(|status| !(filing.released && *status == Status::PendingApproval));
    let (manual_machine, manual_os) = manual_routing(conn, ticket, author)?;
    let (mut add_labels, remove_labels) =
        reconcile_machine_labels(ticket, filing, origin, manual_machine);
    if let Some(fleet_need) = ticket.new_fleet_need(filing) {
        add_labels.push(fleet_need);
    }
    let needs_os = (!manual_os).then_some(filing.fields.needs_os).flatten();
    Ok(vec![
        Operation::Reopen {
            id: ticket.id.clone(),
        },
        Operation::Update {
            id: ticket.id.clone(),
            set: Some(TicketFields {
                status,
                defer_until,
                title: filing.fields.title.clone(),
                body: filing.fields.body.clone(),
                needs_os,
                ..TicketFields::default()
            }),
            add_labels,
            remove_labels,
            set_meta: meta,
            unset_meta,
        },
        Operation::Comment {
            id: ticket.id.clone(),
            text: format!("{why}\n\n{body}"),
        },
    ])
}

/// Whether anyone other than the ticket's automatic filers and upkeep changed its machine pin
/// labels or its `needs_os` requirement.
fn manual_routing(conn: &Connection, ticket: &Match, author: Author) -> Result<(bool, bool)> {
    let mut automatic: BTreeSet<String> =
        strings(&ticket.metadata, FILERS_KEY).into_iter().collect();
    if automatic.is_empty() {
        automatic.insert(ticket.created_by.clone());
    }
    automatic.insert(UPKEEP.actor.to_owned());
    automatic.insert(author.actor.to_owned());
    let mut manual_machine = false;
    let mut manual_os = false;
    for row in tickets::history(conn, &ticket.id)? {
        if automatic.contains(&row.actor) {
            continue;
        }
        let Some(fields) = row.change.as_object() else {
            continue;
        };
        if fields.get("needs_os").is_some() {
            manual_os = true;
        }
        if let Some(pair) = fields.get("labels").and_then(Value::as_array)
            && pair.len() == 2
            && machine_labels(&pair[0]) != machine_labels(&pair[1])
        {
            manual_machine = true;
        }
    }
    Ok((manual_machine, manual_os))
}

/// Machine pin labels to add and remove so a reopened ticket matches the returning filing's
/// host restriction, without overriding a manual routing decision or touching unrelated labels.
fn reconcile_machine_labels(
    ticket: &Match,
    filing: &Filing,
    origin: Option<&str>,
    manual_machine: bool,
) -> (Vec<String>, Vec<String>) {
    if manual_machine {
        return (Vec::new(), Vec::new());
    }
    let explicit = filing
        .fields
        .labels
        .as_deref()
        .and_then(|labels| from_labels(labels).machine)
        .map(|host| machine_label(&host));
    let desired = explicit.or_else(|| {
        origin
            .filter(|_| !filing.person && !filing.any_machine)
            .map(str::to_owned)
    });
    match desired {
        Some(pin) => {
            let remove = ticket
                .labels
                .iter()
                .filter(|label| is_machine_label(label) && !label.eq_ignore_ascii_case(&pin))
                .cloned()
                .collect();
            let add = (!ticket
                .labels
                .iter()
                .any(|label| label.eq_ignore_ascii_case(&pin)))
            .then_some(pin)
            .into_iter()
            .collect();
            (add, remove)
        }
        None if filing.any_machine => {
            let remove = ticket
                .labels
                .iter()
                .filter(|label| is_machine_label(label))
                .cloned()
                .collect();
            (Vec::new(), remove)
        }
        None => (Vec::new(), Vec::new()),
    }
}

fn machine_labels(value: &Value) -> BTreeSet<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|label| is_machine_label(label))
        .map(str::to_ascii_lowercase)
        .collect()
}

fn is_machine_label(label: &str) -> bool {
    label.starts_with("machine:")
}
