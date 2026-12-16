//! A scheduled failure belongs to the master that ran it. Publishing it as
//! an open tip regression would make unrelated trains verify the check too.
//! Only the owning ticket's gate needs the additional obligation.

use super::super::filing::{CHECKS_KEY, Change, Filed, HUB_LABEL, UPKEEP};
use super::{apply, set_columns};
use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::hub::OpenRegression;
use ignite_core::protocol::tickets::{Operation, Status, Ticket, TicketFields, TicketType};
use ignite_core::time::Timestamp;
use ignite_store::hub::batch::automatic;
use ignite_store::hub::tip_coverage::native::{Repair, repairs, save_repairs};
use ignite_store::hub::{fleet, tickets, tips, train};
use ignite_store::{Result, StoreError};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde_json::Value;

const LABEL: &str = "native-repair";

fn dedicated(ticket: &Ticket) -> bool {
    ticket.labels.iter().any(|label| label == LABEL)
}

pub(crate) fn include_gate(
    conn: &Connection,
    ticket: &str,
    open: &mut Vec<OpenRegression>,
) -> Result<()> {
    for row in repairs(conn)? {
        if let Some(id) = row.owner.filter(|id| id.as_str() == ticket)
            && row.fix.is_none()
            && row.passed.is_none()
            && tickets::load(conn, ticket)?
                .is_some_and(|t| dedicated(&t) && t.status != Status::Closed)
        {
            // A regression on a different platform can share the name.
            open.retain(|r| r.check != row.failure.key.check);
            open.push(OpenRegression {
                check: row.failure.key.check,
                ticket: id,
                off: false,
                retiring: false,
            });
        }
    }
    Ok(())
}

/// Serialize the lookup and automatic ticket writes. The route and upkeep
/// can both arrive here for the same report, including after a restart.
pub(crate) fn reconcile(conn: &mut Connection, now: Timestamp) -> Result<Vec<Filed>> {
    if repairs(conn)?.is_empty() {
        return Ok(Vec::new());
    }
    let mut tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let prior = repairs(&tx)?;
    let mut pending = Vec::new();
    let mut filed = Vec::new();
    for mut row in prior.iter().cloned() {
        let owner = row
            .owner
            .as_ref()
            .map(|id| tickets::load(&tx, id.as_str()))
            .transpose()?
            .flatten();
        if let Some(pass) = &row.passed {
            if let Some(ticket) = owner.filter(|t| dedicated(t) && t.status != Status::Closed) {
                let id = ticket.id.to_string();
                let reason = format!(
                    "The native sweep passed on {} at {pass}.",
                    row.platform.as_str()
                );
                let op = if ticket.status == Status::InProgress {
                    Operation::Comment { id, text: reason }
                } else {
                    fleet::release_reservation(&tx, &id)?;
                    Operation::Close {
                        id,
                        reason,
                        include_ready: false,
                    }
                };
                apply(
                    &mut tx,
                    UPKEEP,
                    row.failure.key.check.as_str(),
                    vec![op],
                    now,
                )?;
            }
            continue;
        }
        if let Some(change) = assign(&mut tx, &mut row, owner, now)? {
            filed.push(change);
        }
        pending.push(row);
    }
    if pending != prior {
        save_repairs(&tx, &pending)?;
    }
    tx.commit()?;
    Ok(filed)
}

fn assign(
    tx: &mut Transaction<'_>,
    row: &mut Repair,
    owner: Option<Ticket>,
    now: Timestamp,
) -> Result<Option<Filed>> {
    let check = &row.failure.key.check;
    if let Some(ticket) = owner.as_ref().filter(|t| t.status != Status::Closed) {
        row.fix = None;
        if dedicated(ticket) {
            row.open_for = Some(row.target.clone());
        }
        return Ok(None);
    }
    if let Some((id, fix)) = verified_repair(tx, row)? {
        row.owner = Some(id);
        row.fix = Some(fix);
        row.open_for = None;
        return Ok(None);
    }
    row.fix = None;
    // The sweep keeps failing at a held-back master until a fix is promoted. Reopening the
    // ticket a worker closed for that same master would hand the same failure to worker
    // after worker. The next failure at another master reopens it.
    if owner.as_ref().is_some_and(dedicated) && row.open_for.as_ref() == Some(&row.target) {
        return Ok(None);
    }
    let platform = row.platform.as_str();
    let body = format!(
        "The native sweep failed `{check}` on {platform} at master `{}`. Run `ignite test {check} --rerun` on {platform}. Repair or revert the cause and verify the check passes.\n\n{}",
        row.target, row.failure.output
    );
    let (ops, change) = if let Some(id) = active_owner(tx, row)? {
        (
            vec![Operation::Comment { id, text: body }],
            Change::Commented,
        )
    } else if let Some(ticket) = owner.filter(dedicated) {
        let id = ticket.id.to_string();
        let columns = ["session", "tree", "machine", "claimed_at", "provider"]
            .map(|column| (column, Value::Null));
        set_columns(tx, &id, UPKEEP.actor, &columns, now)?;
        (
            vec![
                Operation::Reopen { id: id.clone() },
                Operation::Comment { id, text: body },
            ],
            Change::Reopened,
        )
    } else {
        // A large matrix can exhaust the hourly filing allowance. Commit
        // earlier owners and let upkeep retry the remaining checks.
        if automatic::recent_roots(tx, now)?.len() >= automatic::ROOTS_PER_HOUR {
            return Ok(None);
        }
        let fields = TicketFields {
            title: Some(format!("Repair {check} on {platform}")),
            body: Some(body),
            ticket_type: Some(TicketType::Bug),
            status: Some(Status::Open),
            priority: Some(0),
            needs_os: Some(Some(row.platform)),
            metadata: Some([(CHECKS_KEY.into(), serde_json::json!([check]))].into()),
            labels: Some(vec![
                HUB_LABEL.into(),
                LABEL.into(),
                "tier:high".into(),
                format!("check:{}", check.family()),
            ]),
            ..TicketFields::default()
        };
        (
            vec![Operation::Create {
                fields,
                parent: None,
                deps: Vec::new(),
                request_key: None,
            }],
            Change::Created,
        )
    };
    let ticket = apply(tx, UPKEEP, check.as_str(), ops, now)?.expect("a repair has an operation");
    row.owner = Some(parse_ticket(&ticket)?);
    row.open_for = (change != Change::Commented).then(|| row.target.clone());
    Ok(Some(Filed { ticket, change }))
}

fn parse_ticket(id: &str) -> Result<TicketId> {
    TicketId::new(id).map_err(|e| StoreError::Invalid(e.to_string()))
}

fn active_owner(conn: &Connection, row: &Repair) -> Result<Option<String>> {
    let check = &row.failure.key.check;
    let ordinary = conn
        .query_row(
            "SELECT r.ticket FROM regressions r JOIN tickets t ON t.id=r.ticket
         WHERE r.check_name=?1 AND r.state IN (?2,?3) AND t.status!='closed'
           AND coalesce(r.platform,'') IN ('',?4)",
            params![
                check.as_str(),
                tips::OPEN,
                tips::REOPENED,
                row.platform.as_str()
            ],
            |r| r.get(0),
        )
        .optional()?;
    if ordinary.is_some() {
        return Ok(ordinary);
    }
    if let Some(active) = train::status(conn)?.active {
        for (id, repair) in train::repairs::owners(conn, active.pin.train)? {
            if repair.evidence.iter().any(|seen| {
                seen.platform == row.platform
                    && seen.result.as_ref().is_some_and(|key| key.check == *check)
            }) && tickets::load(conn, id.as_str())?.is_some_and(|t| t.status != Status::Closed)
            {
                return Ok(Some(id.to_string()));
            }
        }
    }
    Ok(None)
}

/// A gate pass binds the check and platform to a specific landing. A later
/// unrelated landing or a successful check in a worker's tree proves nothing.
/// Compare promotion prefixes, since the sweep may have held an older master
/// across several releases and a fix may ship after its staging timestamp.
fn verified_repair(conn: &Connection, row: &Repair) -> Result<Option<(TicketId, Commit)>> {
    let key = &row.failure.key;
    let result = conn
        .query_row(
            "SELECT t.id, json_extract(t.landed,'$.commits[#-1]') AS sha
         FROM tickets t
         LEFT JOIN promoted_commits fix ON fix.commit_sha=json_extract(t.landed,'$.commits[#-1]')
         LEFT JOIN promoted_commits pin ON pin.commit_sha=?3
         WHERE t.id IN (SELECT ticket FROM regressions WHERE check_name=?1
                        UNION SELECT ticket FROM check_fix_outcomes WHERE check_name=?1
                        UNION SELECT ticket FROM check_state_changes WHERE check_name=?1
                        UNION SELECT ?4)
           AND t.status='closed' AND t.landed_at IS NOT NULL AND sha IS NOT NULL
           AND json_type(t.metadata,'$.reverted') IS NULL
           AND NOT EXISTS (SELECT 1 FROM json_each(t.landed,'$.commits') WHERE value=?3)
           AND EXISTS (SELECT 1 FROM json_each(t.landed,'$.repair_passes') p
                       WHERE p.value ->> 'check'=?1 AND coalesce(p.value ->> 'platform','')=?2)
           AND (fix.commit_sha IS NULL OR (fix.prefix_sha!=?3 AND fix.promoted_at >
               coalesce(pin.promoted_at, (SELECT verified FROM tips WHERE commit_sha=?3))))
         ORDER BY t.landed_at DESC LIMIT 1",
            params![
                key.check.as_str(),
                key.platform.map_or("", |p| p.as_str()),
                row.target.as_str(),
                row.owner.as_ref().map(TicketId::as_str)
            ],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )
        .optional()?;
    result
        .map(|(id, sha)| {
            Ok((
                parse_ticket(&id)?,
                Commit::new(sha).map_err(|e| StoreError::Invalid(e.to_string()))?,
            ))
        })
        .transpose()
}
