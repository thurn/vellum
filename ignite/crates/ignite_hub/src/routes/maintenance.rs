//! The maintenance round's routes (see [`ignite_core::maintenance`]): the bounded context a round
//! reads, and the merge of a round's own notes into its playbook's notes. The private listener
//! serves them at `POST /maintenance/context` and `POST /maintenance/apply`, each with a body of
//! `{"round": <id>}`, and the cloud listener at the same paths under `/cloud/v1`, where the round
//! must be the work token's own ticket. Both are POSTs with a writer, because reading the context
//! records the theme and the notes read on the round's metadata, and the `ignite` executable
//! sends no token with a GET to the private listener.
//!
//! A round changes the playbook only through [`apply`], which writes only the notes, and only
//! the round's theme, the review cursors, the recent rounds and the next theme. The playbook's
//! body, its other fields and every other ticket stay as a cloud session's token leaves them:
//! readable, and changed only by a fleet writer.

use rusqlite::Connection;
use serde_json::{Value, json};

use ignite_core::ids::TicketId;
use ignite_core::maintenance::{
    ActiveWork, BASE_META, BUG_REPORT_LABEL, Base, BugReport, DEFAULT_REVIEW_DAYS,
    MaintenanceApplied, MaintenanceContext, PLAYBOOK_META, Playbook, RoundResult, THEME_META,
    is_maintenance, merge, next_theme, report_cursor,
};
use ignite_core::protocol::tickets::{
    BatchRequest, Operation, Precondition, Status, Ticket, TicketFields, TicketQuery, TicketType,
};
use ignite_core::time::Timestamp;
use ignite_store::StoreError;
use ignite_store::hub::batch::{self, BatchOutcome};
use ignite_store::hub::tickets;

use super::dispatch::named_files;
use super::{Request, Response};
use crate::auth::Writer;

/// The most bytes of the playbook's body and notes a context holds.
const MAX_PLAYBOOK_BYTES: usize = 64 * 1024;
/// The most bytes of one bug report's body a context holds.
const MAX_REPORT_BYTES: usize = 2 * 1024;
/// The most bug reports and active tickets a context holds.
const MAX_REPORTS: usize = 100;
const MAX_ACTIVE: usize = 200;
/// The most paths a context names for one active ticket.
const MAX_PATHS: usize = 20;
/// How many times an apply merges again after another write to the playbook beat it.
const APPLY_ATTEMPTS: usize = 3;

/// The private listener's routes, if the request's path is one of them.
pub fn handle(conn: &mut Connection, request: &Request, now: Timestamp) -> Option<Response> {
    let apply = match request.path.as_str() {
        "/maintenance/context" => false,
        "/maintenance/apply" => true,
        _ => return None,
    };
    if request.method != "POST" {
        return Some(failure(405, &format!("use POST for {}", request.path)));
    }
    let Some(writer) = &request.writer else {
        return Some(failure(401, "Missing or unknown token"));
    };
    let round = serde_json::from_slice::<Value>(&request.body)
        .ok()
        .and_then(|body| body["round"].as_str().map(str::to_owned));
    let Some(round) = round else {
        return Some(failure(400, "name the round"));
    };
    let round = match tickets::resolve(conn, &round) {
        Ok(Some(round)) => round,
        Ok(None) => return Some(failure(404, "no such ticket")),
        Err(error) => return Some(store_failure(&error)),
    };
    Some(if apply {
        super::maintenance::apply(conn, &round, writer, now)
    } else {
        context(conn, &round, writer, now)
    })
}

/// The round's [`MaintenanceContext`], after recording on the round the theme it takes and the
/// [`Base`] it read.
pub(crate) fn context(
    conn: &mut Connection,
    round: &TicketId,
    writer: &Writer,
    now: Timestamp,
) -> Response {
    run(|| {
        let (ticket, playbook) = round_and_playbook(conn, round, now)?;
        let theme = match theme_of(&ticket) {
            Some(theme) => theme,
            None => next_theme(&playbook.notes).ok_or_else(|| {
                failure(
                    409,
                    &format!(
                        "neither {round}'s `{THEME_META}` metadata nor {}'s notes name a theme",
                        playbook.id
                    ),
                )
            })?,
        };
        let base = Base::read(&playbook.notes, playbook.version, theme);
        record(conn, round, theme, &base, writer, now)?;

        let mut truncated = false;
        let since = report_cursor(&playbook.notes)
            .unwrap_or_else(|| now.plus_seconds(-DEFAULT_REVIEW_DAYS * 86_400.0));
        let active = active_work(conn, round, now, &mut truncated)?;
        let bug_reports = bug_reports(conn, since, now, &mut truncated)?;
        let reply = MaintenanceContext {
            round: round.clone(),
            theme,
            playbook: Playbook {
                id: playbook.id.clone(),
                title: playbook.title.clone(),
                body: bounded(&playbook.body, MAX_PLAYBOOK_BYTES, &mut truncated),
                notes: bounded(&playbook.notes, MAX_PLAYBOOK_BYTES, &mut truncated),
                version: playbook.version,
            },
            active,
            bug_reports_since: since,
            bug_reports,
            truncated,
        };
        Ok(Response::json(200, &json!(reply)))
    })
}

/// Merges the round's own notes into its playbook's notes (see
/// [`ignite_core::maintenance::merge`]), written on condition that the playbook is still at the
/// version merged against, and merged again when another write beat it.
pub(crate) fn apply(
    conn: &mut Connection,
    round: &TicketId,
    writer: &Writer,
    now: Timestamp,
) -> Response {
    run(|| {
        let (ticket, _) = round_and_playbook(conn, round, now)?;
        let result = RoundResult::parse(&ticket.notes).map_err(|error| failure(400, &error))?;
        let (Some(theme), Some(base)) = (
            theme_of(&ticket),
            ticket
                .metadata
                .get(BASE_META)
                .and_then(|base| serde_json::from_value::<Base>(base.clone()).ok()),
        ) else {
            return Err(failure(
                409,
                "read the round's context with `ignite ticket maintenance context` first",
            ));
        };
        for _ in 0..APPLY_ATTEMPTS {
            let (_, playbook) = round_and_playbook(conn, round, now)?;
            let merged = merge(&playbook.notes, &base, theme, &result)
                .map_err(|error| failure(409, &error.to_string()))?;
            let request = BatchRequest {
                preconditions: vec![Precondition::Version {
                    id: playbook.id.clone(),
                    version: playbook.version,
                }],
                ops: vec![Operation::Update {
                    id: playbook.id.as_str().to_owned(),
                    set: Some(TicketFields {
                        notes: Some(merged.notes.clone()),
                        ..TicketFields::default()
                    }),
                    add_labels: Vec::new(),
                    remove_labels: Vec::new(),
                    set_meta: std::collections::BTreeMap::default(),
                    unset_meta: Vec::new(),
                }],
            };
            match batch::apply(conn, &request, &writer.actor, writer.machine.as_str(), now) {
                Ok(BatchOutcome::Applied(_)) => {}
                Ok(BatchOutcome::Conflict(_)) => continue,
                Err(error) => return Err(store_failure(&error)),
            }
            let (_, written) = round_and_playbook(conn, round, now)?;
            // The round's own change is now part of what it read, so applying again after
            // revising its notes is not taken for another round's change.
            let base = Base::read(&written.notes, written.version, theme);
            record(conn, round, theme, &base, writer, now)?;
            let reply = MaintenanceApplied {
                playbook: written.id,
                version: written.version,
                theme,
                next_theme: merged.next_theme,
                kept_cursors: merged.kept_cursors,
            };
            return Ok(Response::json(200, &json!(reply)));
        }
        Err(failure(
            409,
            "the playbook kept changing while the round's notes were merged: apply again",
        ))
    })
}

fn run(route: impl FnOnce() -> Result<Response, Response>) -> Response {
    route().unwrap_or_else(|response| response)
}

fn theme_of(round: &Ticket) -> Option<u32> {
    round
        .metadata
        .get(THEME_META)
        .and_then(Value::as_u64)
        .and_then(|theme| u32::try_from(theme).ok())
}

/// The round, which must be an open maintenance round, and its playbook: the nearest ancestor
/// that is a maintenance meta-ticket, else the one its [`PLAYBOOK_META`] names, else the only
/// maintenance meta-ticket that is not closed.
fn round_and_playbook(
    conn: &Connection,
    round: &TicketId,
    now: Timestamp,
) -> Result<(Ticket, Ticket), Response> {
    let ticket = get(conn, round, now)?.ok_or_else(|| failure(404, "no such ticket"))?;
    if !is_maintenance(&ticket.labels)
        || ticket.ticket_type == TicketType::Meta
        || ticket.status == Status::Closed
    {
        return Err(failure(
            403,
            &format!("{round} is not an open maintenance round"),
        ));
    }
    let is_playbook = |t: &Ticket| t.ticket_type == TicketType::Meta && is_maintenance(&t.labels);
    let mut ancestor = round.parent();
    while let Some(id) = ancestor {
        if let Some(found) = get(conn, &id, now)?.filter(is_playbook) {
            return Ok((ticket, found));
        }
        ancestor = id.parent();
    }
    if let Some(named) = ticket.metadata.get(PLAYBOOK_META).and_then(Value::as_str) {
        let id = tickets::resolve(conn, named)
            .map_err(|error| store_failure(&error))?
            .ok_or_else(|| failure(404, &format!("no playbook {named}")))?;
        let found = get(conn, &id, now)?.filter(is_playbook);
        let found = found
            .ok_or_else(|| failure(409, &format!("{named} is not a maintenance meta-ticket")))?;
        return Ok((ticket, found));
    }
    let query = TicketQuery {
        label: vec![ignite_core::protocol::tickets::MAINTENANCE_LABEL.to_owned()],
        ticket_type: Some(TicketType::Meta),
        all: true,
        ..TicketQuery::default()
    };
    let mut open: Vec<Ticket> = tickets::list(conn, &query, now)
        .map_err(|error| store_failure(&error))?
        .into_iter()
        .filter(|t| t.status != Status::Closed)
        .collect();
    match open.len() {
        1 => Ok((ticket, open.remove(0))),
        count => Err(failure(
            409,
            &format!(
                "{round} is under no maintenance meta-ticket and {count} are open: set its \
                 `{PLAYBOOK_META}` metadata"
            ),
        )),
    }
}

fn get(conn: &Connection, id: &TicketId, now: Timestamp) -> Result<Option<Ticket>, Response> {
    tickets::get(conn, id.as_str(), false, false, now)
        .map(|detail| detail.map(|detail| detail.ticket))
        .map_err(|error| store_failure(&error))
}

/// Records the round's theme and the [`Base`] it read on its metadata, as the hub's own write.
fn record(
    conn: &mut Connection,
    round: &TicketId,
    theme: u32,
    base: &Base,
    writer: &Writer,
    now: Timestamp,
) -> Result<(), Response> {
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops: vec![Operation::Update {
            id: round.as_str().to_owned(),
            set: None,
            add_labels: Vec::new(),
            remove_labels: Vec::new(),
            set_meta: [
                (THEME_META.to_owned(), json!(theme)),
                (BASE_META.to_owned(), json!(base)),
            ]
            .into(),
            unset_meta: Vec::new(),
        }],
    };
    match batch::apply(conn, &request, &writer.actor, writer.machine.as_str(), now) {
        Ok(BatchOutcome::Applied(_)) => Ok(()),
        Ok(BatchOutcome::Conflict(_)) => Err(failure(409, "the round changed: try again")),
        Err(error) => Err(store_failure(&error)),
    }
}

/// The tickets in progress other than the round, and the paths each one's text names.
fn active_work(
    conn: &Connection,
    round: &TicketId,
    now: Timestamp,
    truncated: &mut bool,
) -> Result<Vec<ActiveWork>, Response> {
    let query = TicketQuery {
        status: Some(Status::InProgress),
        ..TicketQuery::default()
    };
    let listed = tickets::list(conn, &query, now).map_err(|error| store_failure(&error))?;
    let mut active: Vec<ActiveWork> = listed
        .into_iter()
        .filter(|ticket| &ticket.id != round)
        .map(|ticket| {
            let mut paths = named_files(&format!("{}\n{}", ticket.body, ticket.acceptance));
            if paths.len() > MAX_PATHS {
                paths.truncate(MAX_PATHS);
                *truncated = true;
            }
            ActiveWork {
                id: ticket.id,
                title: ticket.title,
                paths,
            }
        })
        .collect();
    if active.len() > MAX_ACTIVE {
        active.truncate(MAX_ACTIVE);
        *truncated = true;
    }
    Ok(active)
}

/// The bug reports filed or closed since `since`, newest first, without their metadata or
/// attachments.
fn bug_reports(
    conn: &Connection,
    since: Timestamp,
    now: Timestamp,
    truncated: &mut bool,
) -> Result<Vec<BugReport>, Response> {
    let query = TicketQuery {
        label: vec![BUG_REPORT_LABEL.to_owned()],
        all: true,
        ..TicketQuery::default()
    };
    let listed = tickets::list(conn, &query, now).map_err(|error| store_failure(&error))?;
    let mut reports: Vec<BugReport> = listed
        .into_iter()
        .filter(|t| t.created_at >= since || t.closed_at.is_some_and(|at| at >= since))
        .map(|t| BugReport {
            body: bounded(&t.body, MAX_REPORT_BYTES, truncated),
            id: t.id,
            title: t.title,
            status: t.status,
            created_at: t.created_at,
            closed_at: t.closed_at,
            close_reason: t.close_reason,
        })
        .collect();
    reports.sort_by(|a, b| {
        let latest = |r: &BugReport| r.closed_at.unwrap_or(r.created_at).max(r.created_at);
        latest(b).cmp(&latest(a))
    });
    if reports.len() > MAX_REPORTS {
        reports.truncate(MAX_REPORTS);
        *truncated = true;
    }
    Ok(reports)
}

/// `text` cut to at most `max` bytes at a character boundary.
fn bounded(text: &str, max: usize, truncated: &mut bool) -> String {
    if text.len() <= max {
        return text.to_owned();
    }
    *truncated = true;
    let mut end = max;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_owned()
}

fn failure(status: u16, message: &str) -> Response {
    Response::json(status, &json!({ "error": message }))
}

fn store_failure(error: &StoreError) -> Response {
    if error.is_busy() {
        return Response::busy(error);
    }
    match error {
        StoreError::NotFound(message) => failure(404, message),
        StoreError::Rejected(message) => failure(400, message),
        other => failure(500, &other.to_string()),
    }
}
