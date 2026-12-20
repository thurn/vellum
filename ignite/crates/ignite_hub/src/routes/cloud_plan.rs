//! A cloud coordinator can list open descendants and check its parent plan.

use rusqlite::{Connection, TransactionBehavior};
use serde_json::json;

use ignite_core::plan::Plan;
use ignite_core::protocol::tickets::{TicketQuery, TicketType};
use ignite_core::time::Timestamp;
use ignite_store::hub::cloud_tokens::Grant;
use ignite_store::hub::{fleet, fleet_settings, tickets};

use super::cloud_work::{coordinator, not_found};
use super::{Response, failure};

/// Check the current role and parent in the same snapshot as the graph. A list can name
/// any epic the session can read, but only the parent plan needs closed tickets and edges.
pub(super) fn coordinator_read(
    conn: &mut Connection,
    grant: &Grant,
    query: &[(String, String)],
    plan: bool,
    now: Timestamp,
) -> ignite_store::Result<Response> {
    // This snapshot only reads. Keep the writer lock available to other sessions.
    let snapshot = conn.transaction_with_behavior(TransactionBehavior::Deferred)?;
    let Some(own) = coordinator(&snapshot, grant)? else {
        return Ok(failure(
            403,
            "only a coordinator may read descendants or check a plan",
        ));
    };
    let key = if plan { "epic" } else { "ancestor" };
    let [(name, value)] = query else {
        return Ok(failure(400, &format!("name one {key}")));
    };
    if name != key || value.is_empty() {
        return Ok(failure(400, &format!("name one {key}")));
    }
    let Some(id) = tickets::resolve(&snapshot, value)? else {
        return Ok(not_found());
    };
    if plan && own.parent.as_ref() != Some(&id) {
        return Ok(failure(403, "a coordinator checks only its parent epic"));
    }
    let Some(epic) = tickets::load(&snapshot, id.as_str())? else {
        return Ok(not_found());
    };
    if epic.ticket_type != TicketType::Epic {
        return Ok(failure(400, "name an epic"));
    }
    let query = TicketQuery {
        ancestor: Some(id),
        all: plan,
        ..TicketQuery::default()
    };
    let descendants = tickets::list(&snapshot, &query, now)?;
    if !plan {
        return Ok(Response::json(200, &json!(descendants)));
    }
    let input = Plan::new(
        epic,
        descendants,
        tickets::graph(&snapshot, false, now)?,
        fleet::machines(&snapshot)?
            .into_iter()
            .map(|machine| machine.name),
        fleet_settings::settings(&snapshot)?.providers.into_keys(),
    );
    Ok(Response::json(200, &json!(input)))
}
