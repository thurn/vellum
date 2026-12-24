//! `POST /comparisons`, and `POST /cloud/v1/comparisons` for a cloud session: what is known of
//! the checks a landing found failing, and which landing compares them with `staging` (see
//! `ignite_store::hub::staging_comparisons`).

use rusqlite::Connection;
use serde_json::json;

use ignite_core::ids::TicketId;
use ignite_core::protocol::hub::{ComparisonRequest, ComparisonStep};
use ignite_core::time::Timestamp;
use ignite_store::hub::staging_comparisons::{self, Place};

use super::cloud::redact_text;
use super::{Request, Response};

/// The response if this module owns the request's path.
pub fn handle(conn: &mut Connection, request: &Request, now: Timestamp) -> Option<Response> {
    if request.path != "/comparisons" {
        return None;
    }
    Some(if request.method != "POST" {
        failure(405, "use POST for /comparisons")
    } else if request.writer.is_none() {
        failure(401, "writes need a registered machine's token")
    } else {
        match serde_json::from_slice(&request.body) {
            Ok(ask) => answer(conn, Place::Fleet, &ask, now),
            Err(error) => failure(400, &format!("the body must be a comparison: {error}")),
        }
    })
}

/// A cloud session's request, which is always for its own ticket's landing. Its verdicts reach
/// other cloud sessions, so they are redacted like its other reports.
pub(super) fn cloud(
    conn: &mut Connection,
    ticket: &TicketId,
    body: &[u8],
    now: Timestamp,
) -> Response {
    let Ok(mut ask) = serde_json::from_slice::<ComparisonRequest>(body) else {
        return failure(400, "the body must be a comparison");
    };
    ask.ticket = ticket.clone();
    if let ComparisonStep::End { verdicts, .. } = &mut ask.step {
        for verdict in verdicts {
            verdict.output = redact_text(&verdict.output);
        }
    }
    answer(conn, Place::Cloud, &ask, now)
}

fn answer(
    conn: &mut Connection,
    place: Place,
    ask: &ComparisonRequest,
    now: Timestamp,
) -> Response {
    match staging_comparisons::answer(conn, place, ask, now) {
        Ok(reply) => Response::json(200, &json!(reply)),
        Err(error) if error.is_busy() => Response::busy(&error),
        Err(error) => failure(500, &error.to_string()),
    }
}

fn failure(status: u16, error: &str) -> Response {
    Response::json(status, &json!({ "error": error }))
}
