//! Pauses a scheduled sweep that keeps running without a result, and files one ticket about it.
//!
//! A sweep looks for bugs with a daily budget of CPU time, and nothing waits for it, so one that
//! is slow, small or late needs nobody. One that spends its budget for three days without a
//! single result finds nothing: its build fails, or each check costs more than a turn. It stops
//! running until a worker has fixed it, made it smaller or deleted it. In December 2026
//! `client-corpus` took 474 minutes of one day for none of its 44 results.
//!
//! A sweep whose host is off or too busy to start it has made no attempt, so it is not paused.

use ignite_core::protocol::tickets::{TicketFields, TicketType};
use ignite_core::time::Timestamp;
use ignite_store::Result;
use ignite_store::hub::tip_coverage::native;
use rusqlite::Connection;

use super::filing::{self, Filed, Filing, HUB_LABEL, UPKEEP};
use super::signature::Signature;

/// The signature category of these tickets, whose subject is `<platform>/<family>`.
const CATEGORY: &str = "silent-sweep";

pub(super) fn file(conn: &mut Connection, now: Timestamp) -> Result<Vec<Filed>> {
    native::resume(conn, now)?;
    let mut filed = Vec::new();
    for row in native::active(conn)? {
        if row.paused.is_some() || !row.silent(now) {
            continue;
        }
        let family = &row.schedule.family;
        let platform = row.schedule.platform;
        let host = row.schedule.host.as_deref().unwrap_or("no eligible host");
        let since = row.fruitless_since.unwrap_or(now);
        let filing = Filing {
            signature: Signature::of_subject(&format!("{platform}/{family}"), CATEGORY),
            evidence: since.to_string(),
            fields: TicketFields {
                title: Some(format!("{family} on {platform} gives no results")),
                body: Some(format!(
                    "The scheduled sweep of `{family}` on {platform} ({host}) has run {} times \
                     since {since} without one result, so Ignite has paused it. {}\n\n\
                     A sweep only looks for bugs with spare CPU time. Decide which of these \
                     gives the most for the least work, do it, and close this ticket: fix what \
                     stops it, make its checks smaller or faster, raise its `cpu_minutes` if one \
                     check costs more than the budget, or delete the family if it rarely finds \
                     anything. The sweep starts again when this ticket closes, so do not close \
                     it without a change.",
                    row.fruitless,
                    row.why_unfinished(now)
                )),
                ticket_type: Some(TicketType::Bug),
                priority: Some(2),
                labels: Some(vec![
                    HUB_LABEL.to_owned(),
                    "tier:light".to_owned(),
                    format!("check:{family}"),
                ]),
                ..TicketFields::default()
            },
            deps: Vec::new(),
            released: true,
            person: false,
            any_machine: true,
        };
        let ticket = filing::file(conn, UPKEEP, &filing, now)?;
        let id = ticket
            .ticket
            .parse()
            .map_err(|e| ignite_store::StoreError::Invalid(format!("{}: {e}", ticket.ticket)))?;
        native::pause(conn, family, platform, &id)?;
        filed.push(ticket);
    }
    Ok(filed)
}

#[cfg(test)]
#[path = "silent_sweeps_tests.rs"]
mod tests;
