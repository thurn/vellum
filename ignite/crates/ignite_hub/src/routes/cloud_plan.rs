//! `ignite plan check` from a cloud session.

use rusqlite::{Connection, TransactionBehavior};
use serde_json::json;

use ignite_core::plan::Plan;
use ignite_core::protocol::tickets::{TicketQuery, TicketType};
use ignite_core::time::Timestamp;
use ignite_store::hub::{fleet, fleet_settings, tickets};

use super::cloud_work::not_found;
use super::{Response, failure};

/// `GET /cloud/v1/plan?epic=<id>`: what `ignite plan check` reads of an epic, from one snapshot.
/// The hub builds it because the fleet's settings, which a fleet machine reads for itself, stay
/// off the cloud listener.
pub(super) fn plan(
    conn: &mut Connection,
    query: &[(String, String)],
    now: Timestamp,
) -> ignite_store::Result<Response> {
    // This snapshot only reads. Keep the writer lock available to other sessions.
    let snapshot = conn.transaction_with_behavior(TransactionBehavior::Deferred)?;
    let [(name, value)] = query else {
        return Ok(failure(400, "name one epic"));
    };
    if name != "epic" || value.is_empty() {
        return Ok(failure(400, "name one epic"));
    }
    let Some(id) = tickets::resolve(&snapshot, value)? else {
        return Ok(not_found());
    };
    let Some(target) = tickets::load(&snapshot, id.as_str())? else {
        return Ok(not_found());
    };
    if target.ticket_type != TicketType::Epic {
        return Ok(failure(400, "name an epic"));
    }
    let query = TicketQuery {
        ancestor: Some(id),
        all: true,
        ..TicketQuery::default()
    };
    let descendants = tickets::list(&snapshot, &query, now)?;
    let input = Plan::new(
        target,
        descendants,
        tickets::graph(&snapshot, false, now)?,
        fleet::machines(&snapshot)?
            .into_iter()
            .map(|machine| machine.name),
        fleet_settings::settings(&snapshot)?.providers.into_keys(),
    );
    Ok(Response::json(200, &json!(input)))
}
