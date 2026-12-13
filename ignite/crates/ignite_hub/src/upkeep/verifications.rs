//! Closing requests to verify a staging failure once `staging` has moved past their commit.
//!
//! A cloud landing that sees a check fail at the `staging` tip asks the fleet to run that check
//! at that exact commit ([`crate::routes::checks::baseline`]). When `staging` advances first,
//! the request can no longer be answered: the landing retries against the new tip and files a
//! new request if the check still fails there. Workers used to claim such requests only to find
//! `staging` had moved and close them as superseded, which cost a turn each and made the
//! filing-loop detector ([`super::filing_loops`]) report the kind. Upkeep now closes every
//! unclaimed request whose commit is no longer the tip. A request a worker already claimed is
//! left to that worker.

use rusqlite::Connection;

use ignite_core::protocol::tickets::{Operation, Status};
use ignite_core::time::Timestamp;
use ignite_store::Result;
use ignite_store::hub::tickets;

use super::clearing;
use super::filing::UPKEEP;
use crate::routes::checks::baseline::VERIFICATION_KEY;
use crate::staging_landings::StagingCheck;

/// Closes each open verification request filed for a commit other than the `staging` tip;
/// returns the tickets closed. Fetches `staging` only when such a request is open.
pub fn close_superseded(
    conn: &mut Connection,
    staging: Option<&mut StagingCheck<'_>>,
    now: Timestamp,
) -> Result<Vec<String>> {
    let open: Vec<(String, String)> = conn
        .prepare(&format!(
            "SELECT id, metadata ->> '$.{VERIFICATION_KEY}.baseline' FROM tickets
             WHERE status = 'open' AND created_by = ?1
               AND metadata ->> '$.{VERIFICATION_KEY}.baseline' IS NOT NULL"
        ))?
        .query_map([UPKEEP.actor], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let Some(staging) = staging.filter(|_| !open.is_empty()) else {
        return Ok(Vec::new());
    };
    let Some(tip) = staging.tip()? else {
        return Ok(Vec::new());
    };
    let mut closed = Vec::new();
    for (id, baseline) in open {
        if baseline == tip.as_str() {
            continue;
        }
        let Some(ticket) = tickets::load(conn, &id)? else {
            continue;
        };
        if ticket.status != Status::Open {
            continue;
        }
        let reason = format!(
            "Superseded: staging advanced from {baseline} to {tip} before a worker claimed this \
             request, so the check can no longer be verified at the commit it names."
        );
        let ops = vec![Operation::Close {
            id: id.clone(),
            reason,
            include_ready: false,
        }];
        if clearing::apply(conn, &ticket, ops, now)? {
            closed.push(id);
        }
    }
    Ok(closed)
}

#[cfg(test)]
#[path = "verifications_tests.rs"]
mod tests;
