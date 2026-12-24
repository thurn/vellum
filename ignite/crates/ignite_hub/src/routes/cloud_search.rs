//! A cloud session's search of every ticket, so that it can find out whether a fault it is about
//! to file already has a ticket in another epic.

use rusqlite::Connection;
use serde_json::{Value, json};

use ignite_core::protocol::tickets::TicketQuery;
use ignite_core::time::Timestamp;
use ignite_store::StoreError;
use ignite_store::hub::tickets;

use super::{Response, failure};

/// The most tickets one search answers.
const MAX_RESULTS: u32 = 20;

/// `GET /cloud/v1/search`: what the private `GET /tickets?search=` finds, cut to
/// [`MAX_RESULTS`] tickets and to the fields that a list prints. A session may read any ticket
/// by its ID, so this shows it nothing it could not read already.
pub(super) fn search(conn: &Connection, query: &[(String, String)], now: Timestamp) -> Response {
    let query = match parse(query) {
        Ok(query) => query,
        Err(message) => return failure(400, &message),
    };
    match tickets::list(conn, &query, now) {
        Ok(found) => {
            let found: Vec<Value> = found
                .iter()
                .map(|ticket| {
                    json!({
                        "id": ticket.id,
                        "title": ticket.title,
                        "status": ticket.status,
                        "priority": ticket.priority,
                        "labels": ticket.labels,
                    })
                })
                .collect();
            Response::json(200, &json!(found))
        }
        Err(StoreError::Rejected(message)) => failure(400, &message),
        Err(error) if error.is_busy() => Response::busy(&error),
        Err(error) => failure(500, &error.to_string()),
    }
}

fn parse(pairs: &[(String, String)]) -> Result<TicketQuery, String> {
    let mut query = TicketQuery {
        limit: Some(MAX_RESULTS),
        ..TicketQuery::default()
    };
    for (name, value) in pairs {
        match name.as_str() {
            "search" => query.search = Some(value.clone()),
            "status" => {
                let status = serde_json::from_value(json!(value));
                query.status = Some(status.map_err(|_| format!("unknown status {value}"))?);
            }
            "limit" => {
                let limit: u32 = value
                    .parse()
                    .map_err(|_| "limit must be a nonnegative integer".to_owned())?;
                query.limit = Some(limit.min(MAX_RESULTS));
            }
            _ => return Err(format!("a cloud session cannot search by {name}")),
        }
    }
    if query.search.is_none() {
        return Err("search query is required".to_owned());
    }
    Ok(query)
}
