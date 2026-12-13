//! Immediate disposition of a candidate failure. Only switch a check off
//! when a ticket already holds its repair and it is still eligible.

use super::{CheckName, MachineId, Policy, Result, StoreError, Timestamp};
use crate::hub::check_state::{self, Switch};
use ignite_core::protocol::hub::CheckState;
use ignite_core::tipround::shared::Disposition;
use rusqlite::{Connection, OptionalExtension, params};

pub(super) fn decide(
    conn: &Connection,
    policy: &Policy,
    check: &CheckName,
    machine: Option<&MachineId>,
    now: Timestamp,
) -> Result<Disposition> {
    let Some(protected) = policy
        .protected
        .as_ref()
        .filter(|_| policy.candidate.revert_first)
    else {
        return Err(StoreError::Rejected(
            "the candidate switch-off policy is not active".into(),
        ));
    };
    if protected.contains(check.family()) || protected.contains(check.as_str()) {
        return Ok(Disposition::Keep);
    }
    let check = check.as_str();
    let since = now.plus_seconds(-30.0 * 86_400.0);
    let (repairs, products, flaky): (bool, bool, bool) = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM check_fix_outcomes
                       WHERE check_name=?1 AND at BETWEEN ?2 AND ?3
                         AND outcome IN ('test-only','harness','none')),
                EXISTS(SELECT 1 FROM check_fix_outcomes
                       WHERE check_name=?1 AND at BETWEEN ?2 AND ?3 AND outcome='product'),
                EXISTS(SELECT 1 FROM flaky WHERE check_name=?1 AND at BETWEEN ?2 AND ?3)",
        params![check, since.to_string(), now.to_string()],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;
    if !flaky && (!repairs || products) {
        return Ok(Disposition::Keep);
    }
    let ticket: Option<String> = conn
        .query_row(
            "SELECT r.ticket FROM regressions r JOIN tickets t ON t.id=r.ticket
         WHERE r.check_name=?1 AND t.status!='closed' AND r.state IN ('open','reopened')",
            [check],
            |row| row.get(0),
        )
        .optional()?;
    let Some(ticket) = ticket else {
        return Ok(Disposition::NeedsTicket);
    };
    let note = if flaky {
        "A candidate failed this check after a flaky run in the last 30 days."
    } else {
        "This check failed a candidate after repairs with no product catches in the last 30 days."
    };
    let prior = check_state::switch(
        conn,
        &Switch {
            check,
            state: CheckState::Off,
            actor: "candidate",
            machine: machine.map_or("hub", MachineId::as_str),
            ticket: Some(&ticket),
            note,
            at: now,
        },
    )?;
    if prior.is_none() {
        return Err(StoreError::Rejected(format!(
            "cannot switch off an unlisted check {check}"
        )));
    }
    Ok(Disposition::Off)
}
