//! Cloud session descendant lists and a coordinator's parent plan check.

use rusqlite::{Connection, TransactionBehavior};
use serde_json::json;

use ignite_core::plan::Plan;
use ignite_core::protocol::tickets::{Operation, TicketQuery, TicketType};
use ignite_core::time::Timestamp;
use ignite_store::StoreError;
use ignite_store::hub::cloud_tokens::Grant;
use ignite_store::hub::{batch, fleet, fleet_settings, tickets};

use super::cloud_work::{coordinator, not_found};
use super::{Response, failure};

/// The outermost epic of a `dep_add` endpoint (`id` or `on`), resolving `$<index>` through
/// earlier `create` operations in the same batch. Returns `Err(())` when `$<index>` does not
/// point to an earlier `create`.
pub(super) fn endpoint_outer_epic(
    conn: &Connection,
    earlier: &[Operation],
    endpoint: &str,
) -> Result<Result<Option<String>, ()>, StoreError> {
    let mut current = endpoint;
    let mut limit = earlier.len();
    while let Some(raw_index) = current.strip_prefix('$') {
        let Some(index) = raw_index.parse::<usize>().ok().filter(|&i| i < limit) else {
            return Ok(Err(()));
        };
        let Operation::Create { parent, .. } = &earlier[index] else {
            return Ok(Err(()));
        };
        let Some(parent) = parent.as_deref() else {
            return Ok(Ok(None));
        };
        limit = index;
        current = parent;
    }
    let Some(resolved) = tickets::resolve(conn, current)? else {
        return Ok(Ok(None));
    };
    Ok(Ok(batch::outer_epic(conn, resolved.as_str())?))
}

/// Check the current role, epic and parent in the same snapshot as the graph. Every cloud
/// session may list open descendants of its own outermost epic or a ticket below it. A
/// coordinator may list any epic and check its direct parent epic's plan.
pub(super) fn coordinator_read(
    conn: &mut Connection,
    grant: &Grant,
    query: &[(String, String)],
    plan: bool,
    now: Timestamp,
) -> ignite_store::Result<Response> {
    // This snapshot only reads. Keep the writer lock available to other sessions.
    let snapshot = conn.transaction_with_behavior(TransactionBehavior::Deferred)?;
    let own_coordinator = coordinator(&snapshot, grant)?;
    if plan && own_coordinator.is_none() {
        return Ok(failure(
            403,
            "only a coordinator may check a plan; a cloud session may only list open tickets of \
             its own epic",
        ));
    }
    let key = if plan { "epic" } else { "ancestor" };
    let missing = if plan {
        "name one epic"
    } else {
        "a cloud session lists tickets only with one --ancestor <id>"
    };
    let [(name, value)] = query else {
        return Ok(failure(400, missing));
    };
    if name != key || value.is_empty() {
        return Ok(failure(400, missing));
    }
    let Some(id) = tickets::resolve(&snapshot, value)? else {
        return Ok(not_found());
    };
    if plan && own_coordinator.as_ref().and_then(|t| t.parent.as_ref()) != Some(&id) {
        return Ok(failure(403, "a coordinator checks only its parent epic"));
    }
    let Some(target) = tickets::load(&snapshot, id.as_str())? else {
        return Ok(not_found());
    };
    if plan {
        if target.ticket_type != TicketType::Epic {
            return Ok(failure(400, "name an epic"));
        }
    } else {
        let own_epic = batch::outer_epic(&snapshot, grant.ticket.as_str())?;
        let target_epic = batch::outer_epic(&snapshot, id.as_str())?;
        let in_own_epic = own_epic.is_some() && target_epic == own_epic;
        if own_coordinator.is_some() {
            if target.ticket_type != TicketType::Epic && !in_own_epic {
                return Ok(failure(400, "name an epic"));
            }
        } else {
            let Some(own_epic) = own_epic else {
                return Ok(failure(
                    403,
                    "a cloud session whose ticket has no epic may not list tickets; only tickets \
                     of the session's own epic may be listed",
                ));
            };
            if !in_own_epic {
                return Ok(failure(
                    403,
                    &format!("a cloud session lists only tickets of its own epic, {own_epic}"),
                ));
            }
        }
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
