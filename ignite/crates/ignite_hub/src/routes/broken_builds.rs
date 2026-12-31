//! `POST /broken-builds`, and `POST /cloud/v1/broken-builds` for a cloud session: a landing found
//! that a build fails at `staging`, and the hub files the ticket that repairs it (see
//! `crate::upkeep::filing::file_broken_build`).

use rusqlite::Connection;
use serde_json::json;

use ignite_core::ids::TicketId;
use ignite_core::protocol::hub::{BrokenBuildFiled, BrokenBuildReport};
use ignite_core::time::Timestamp;

use super::cloud::redact_text;
use super::{Request, Response};

/// The response if this module owns the request's path.
pub fn handle(conn: &mut Connection, request: &Request, now: Timestamp) -> Option<Response> {
    if request.path != "/broken-builds" {
        return None;
    }
    Some(if request.method != "POST" {
        failure(405, "use POST for /broken-builds")
    } else if request.writer.is_none() {
        failure(401, "writes need a registered machine's token")
    } else {
        match serde_json::from_slice(&request.body) {
            Ok(report) => answer(conn, &report, now),
            Err(error) => failure(400, &format!("the body must be a broken build: {error}")),
        }
    })
}

/// A cloud session's report, which is always from its own ticket's landing, redacted like its
/// other reports.
pub(super) fn cloud(
    conn: &mut Connection,
    ticket: &TicketId,
    body: &[u8],
    now: Timestamp,
) -> Response {
    let Ok(mut report) = serde_json::from_slice::<BrokenBuildReport>(body) else {
        return failure(400, "the body must be a broken build");
    };
    report.ticket = ticket.clone();
    report.errors = report
        .errors
        .iter()
        .map(|error| redact_text(error))
        .collect();
    answer(conn, &report, now)
}

fn answer(conn: &mut Connection, report: &BrokenBuildReport, now: Timestamp) -> Response {
    if report.errors.is_empty() {
        return failure(400, "a broken build needs its compiler errors");
    }
    let filed = crate::upkeep::filing::file_broken_build(conn, report, now).and_then(|ticket| {
        ticket
            .parse()
            .map_err(|error| ignite_store::StoreError::Invalid(format!("{ticket}: {error}")))
    });
    match filed {
        Ok(ticket) => Response::json(200, &json!(BrokenBuildFiled { ticket })),
        Err(error) if error.is_busy() => Response::busy(&error),
        Err(error) => failure(500, &error.to_string()),
    }
}

fn failure(status: u16, error: &str) -> Response {
    Response::json(status, &json!({ "error": error }))
}
