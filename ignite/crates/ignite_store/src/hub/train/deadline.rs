//! What the hub does differently once a train is past `[train] deadline_minutes` from its cut.
//!
//! The `[train]` comment in the repository's configuration said a train fits in about two and a
//! half hours, but nothing held a train to that. Train 4 took more than eight hours, and train 5
//! was still verifying its fifth generation nine hours after its cut. Each overrun had its own
//! cause, and every one of them ran for hours because each rule chose completeness over time:
//! repairs waited for every verdict, cached verdicts were invalidated by repairs of client code,
//! and failures with no attributed landing waited out the repair window.
//!
//! Past the deadline the train ships what it has proved. On the hub that means:
//!
//! - The first failure starts the repair window, whatever `repair_after_verdicts` says (see
//!   `settled::repairable`).
//! - A repair that changes the inputs of more than a quarter of the generation's verdicts is
//!   refused unless it fixes a protected check, a build or a check with a past product defect
//!   ([`refuse_wide_repair`]). The hub records each refusal for the train and its generation
//!   ([`keep_refused`]), and upkeep switches the refused checks off for the train instead, whether
//!   or not a landing is attributed to their failure. A refusal rolls back the request, so the
//!   record is written after it, in a transaction of its own.
//!
//! Upkeep's part (switching off unattributed failures and refused repairs' failures at once, and
//! telling the repair ticket of a failure with a product catch) is in the hub crate's `upkeep::train_unattributed`.

use std::collections::{BTreeMap, BTreeSet};

use ignite_core::ids::{CheckName, TicketId};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{Append, Pin, Record};
use rusqlite::{Connection, OptionalExtension, params};

use super::{evidence, reject, sql_id};
use crate::Result;
use crate::hub::candidate_round;

/// The share of a generation's verdicts a repair may invalidate past the deadline.
const WIDE_REPAIR_SHARE: f64 = 0.25;

/// Whether the published policy sets a deadline and `record`'s train is past it at `now`.
pub fn past(conn: &Connection, record: &Record, now: Timestamp) -> Result<bool> {
    Ok(candidate_round::policy(conn)?
        .and_then(|policy| policy.train)
        .is_some_and(|settings| settings.past_deadline(record, now)))
}

/// The tickets whose fix of `check` changed product behavior, the record that makes a failure
/// of `check` worth holding a train for. A fix counts only when every check the ticket fixed is
/// of the same family, as in the hub's other uses of the record.
pub fn product_catches(conn: &Connection, check: &str) -> Result<Vec<String>> {
    let mut query = conn.prepare_cached(
        "SELECT DISTINCT o.ticket FROM check_fix_history o
         WHERE o.check_name = ?1 AND o.outcome = 'product'
           AND NOT EXISTS (
               SELECT 1 FROM check_fix_history peer
               WHERE peer.ticket = o.ticket AND peer.close_seq = o.close_seq
                 AND CASE WHEN instr(peer.check_name, ':') > 0
                          THEN substr(peer.check_name, 1, instr(peer.check_name, ':') - 1)
                          ELSE peer.check_name END
                  != CASE WHEN instr(o.check_name, ':') > 0
                          THEN substr(o.check_name, 1, instr(o.check_name, ':') - 1)
                          ELSE o.check_name END
           )
         ORDER BY o.ticket",
    )?;
    let tickets = query
        .query_map([check], |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    Ok(tickets)
}

/// The open ticket that restores `check` after it was switched off, if any.
pub fn restore_ticket(conn: &Connection, check: &str) -> Result<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT t.id FROM tickets t, json_each(t.metadata, '$.ignite_checks') j
             WHERE t.status != 'closed' AND j.value = ?1 ORDER BY t.id LIMIT 1",
            [check],
            |row| row.get(0),
        )
        .optional()?)
}

/// How many of the verdicts at `record`'s head are of checks in `families`, and how many
/// verdicts there are.
fn touched_verdicts(
    conn: &Connection,
    record: &Record,
    families: &BTreeSet<String>,
) -> Result<(usize, usize)> {
    let mut touched = 0;
    let mut total = 0;
    for report in evidence(conn, &record.pin)? {
        for key in report.passed.iter().chain(&report.failed) {
            total += 1;
            if families.contains(key.check.family()) {
                touched += 1;
            }
        }
    }
    Ok((touched, total))
}

/// Refuses `request` with the reason [`wide_refusal`] gives, if it gives one.
pub fn refuse_wide_repair(
    conn: &Connection,
    record: &Record,
    request: &Append,
    fixes: &[CheckName],
    now: Timestamp,
) -> Result<()> {
    match wide_refusal(conn, record, request, fixes, now)? {
        Some(reason) => Err(reject(&reason)),
        None => Ok(()),
    }
}

/// Upkeep cannot switch these checks off. Refusing their repair on cost alone
/// would leave the train waiting for a repair it cannot accept.
pub fn must_keep(policy: &ignite_core::tipround::shared::Policy, check: &str) -> bool {
    let family = check.split(':').next().unwrap_or_default();
    policy.builds.contains(family)
        || policy
            .protected
            .as_ref()
            .is_some_and(|names| names.contains(family) || names.contains(check))
}

/// Why the hub refuses `request` as too wide: `record`'s train is past its deadline, the repair
/// changes the inputs of more than a quarter of the generation's verdicts, and none of `fixes`
/// must stay on or has caught a product defect before. A repair from a daemon that does not report the families
/// it touches is never refused.
pub fn wide_refusal(
    conn: &Connection,
    record: &Record,
    request: &Append,
    fixes: &[CheckName],
    now: Timestamp,
) -> Result<Option<String>> {
    let Some(families) = &request.touched_families else {
        return Ok(None);
    };
    if !past(conn, record, now)? {
        return Ok(None);
    }
    let (touched, total) = touched_verdicts(conn, record, families)?;
    #[expect(
        clippy::cast_precision_loss,
        reason = "verdict counts are far below 2^52"
    )]
    if total == 0 || (touched as f64) <= WIDE_REPAIR_SHARE * total as f64 {
        return Ok(None);
    }
    let policy = candidate_round::policy(conn)?;
    for check in fixes {
        // Upkeep cannot switch off a check inherited from a previous train.
        if record
            .owed
            .iter()
            .any(|owed| owed.checks.iter().any(|key| &key.check == check))
            || policy
                .as_ref()
                .is_some_and(|p| must_keep(p, check.as_str()))
            || !product_catches(conn, check.as_str())?.is_empty()
        {
            return Ok(None);
        }
    }
    let restores: Vec<String> = fixes
        .iter()
        .map(|check| {
            Ok(match restore_ticket(conn, check.as_str())? {
                Some(ticket) => format!("{check} (restore ticket {ticket})"),
                None => {
                    format!("{check} (upkeep files its restore ticket when it switches it off)")
                }
            })
        })
        .collect::<Result<_>>()?;
    let restores = if restores.is_empty() {
        "the failing check".to_owned()
    } else {
        restores.join(", ")
    };
    Ok(Some(format!(
        "release train {} is past its deadline, and this repair changes the inputs of {touched} \
         of the generation's {total} verdicts, which would all run again. No check it fixes has \
         caught a product defect, so upkeep switches the failure off for the train instead, and the \
         restore ticket repairs it on staging: {restores}.",
        record.pin.train.0
    )))
}

/// Records that the hub refused `ticket`'s repair of `checks` at `pin` as too wide.
pub(super) fn keep_refused(
    conn: &Connection,
    pin: &Pin,
    ticket: &TicketId,
    checks: &[CheckName],
    now: Timestamp,
) -> Result<()> {
    for check in checks {
        conn.execute(
            "INSERT INTO train_refused_repairs(train,generation,check_name,ticket,refused_at)
             VALUES(?1,?2,?3,?4,?5) ON CONFLICT DO NOTHING",
            params![
                sql_id(pin.train.0)?,
                sql_id(pin.generation)?,
                check.as_str(),
                ticket.as_str(),
                now.to_string()
            ],
        )?;
    }
    Ok(())
}

/// The checks whose repair the hub refused as too wide at `pin`, each with the repair's ticket.
pub fn refused(conn: &Connection, pin: &Pin) -> Result<BTreeMap<CheckName, TicketId>> {
    let mut query = conn.prepare_cached(
        "SELECT check_name, ticket FROM train_refused_repairs WHERE train=?1 AND generation=?2",
    )?;
    let rows = query
        .query_map(
            params![sql_id(pin.train.0)?, sql_id(pin.generation)?],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    rows.into_iter()
        .map(|(check, ticket)| {
            Ok((
                check
                    .parse()
                    .map_err(|e| reject(&format!("{check}: {e}")))?,
                ticket
                    .parse()
                    .map_err(|e| reject(&format!("{ticket}: {e}")))?,
            ))
        })
        .collect()
}
