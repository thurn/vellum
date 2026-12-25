//! `POST /landing-protection`, and `POST /cloud/v1/landing-protection` for a cloud session: the
//! landings that rebase conflicts ended, and those the hub protects from them (see
//! `ignite_store::hub::landing_protection`).

use rusqlite::Connection;
use serde_json::json;

use ignite_core::ids::TicketId;
use ignite_core::protocol::hub::{ProtectionRequest, ProtectionStep};
use ignite_core::time::Timestamp;
use ignite_store::hub::landing_protection;

use super::{Request, Response};

/// The response if this module owns the request's path.
pub fn handle(conn: &mut Connection, request: &Request, now: Timestamp) -> Option<Response> {
    if request.path != "/landing-protection" {
        return None;
    }
    Some(if request.method != "POST" {
        failure(405, "use POST for /landing-protection")
    } else if request.writer.is_none() {
        failure(401, "writes need a registered machine's token")
    } else {
        match serde_json::from_slice(&request.body) {
            Ok(ask) => answer(conn, &ask, now),
            Err(error) => failure(400, &format!("the body must be a protection: {error}")),
        }
    })
}

/// A cloud session's request, which is always for its own ticket's landing. `ended` is
/// called once a request that ends the landing is answered.
pub(super) fn cloud(
    conn: &mut Connection,
    ticket: &TicketId,
    body: &[u8],
    now: Timestamp,
    ended: impl FnOnce(),
) -> Response {
    let Ok(mut ask) = serde_json::from_slice::<ProtectionRequest>(body) else {
        return failure(400, "the body must be a protection");
    };
    ask.ticket = ticket.clone();
    let reply = answer(conn, &ask, now);
    if reply.status == 200 && matches!(ask.step, ProtectionStep::End { .. }) {
        ended();
    }
    reply
}

fn answer(conn: &mut Connection, ask: &ProtectionRequest, now: Timestamp) -> Response {
    match landing_protection::answer(conn, ask, now) {
        Ok(reply) => Response::json(200, &json!(reply)),
        Err(error) if error.is_busy() => Response::busy(&error),
        Err(error) => failure(500, &error.to_string()),
    }
}

fn failure(status: u16, error: &str) -> Response {
    Response::json(status, &json!({ "error": error }))
}
