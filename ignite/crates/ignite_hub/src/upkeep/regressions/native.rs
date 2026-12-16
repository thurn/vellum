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
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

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
///
/// One sweep can fail dozens of checks that share a cause: a nightly oracle
/// run once failed 37, and filing a ticket for each used up the hourly
/// filing allowance while several workers chased the same fault. So the
/// failures of one sweep (its family, platform and master) that no other
/// ticket owns share one dedicated ticket, and each keeps its own row.
pub(crate) fn reconcile(conn: &mut Connection, now: Timestamp) -> Result<Vec<Filed>> {
    if repairs(conn)?.is_empty() {
        return Ok(Vec::new());
    }
    let mut tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let prior = repairs(&tx)?;
    let mut pending: Vec<Repair> = prior
        .iter()
        .filter(|r| r.passed.is_none())
        .cloned()
        .collect();
    let mut sweeps: BTreeMap<(String, String, String), Sweep> = BTreeMap::new();
    let mut active: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, row) in pending.iter_mut().enumerate() {
        let owner = row
            .owner
            .as_ref()
            .map(|id| tickets::load(&tx, id.as_str()))
            .transpose()?
            .flatten();
        let sweep = sweeps.entry(sweep_key(row)).or_default();
        match classify(&tx, row, owner)? {
            Need::Nothing => {}
            Need::Kept(id) => {
                sweep.open.get_or_insert(id);
            }
            Need::Judged(id) => {
                sweep.judged.get_or_insert(id);
            }
            Need::Active(id) => active.entry(id).or_default().push(i),
            Need::Dedicated(closed) => {
                if sweep.closed.is_none() {
                    sweep.closed = closed;
                }
                sweep.rows.push(i);
            }
        }
    }
    let mut filed = Vec::new();
    for (id, rows) in active {
        let body = evidence(&rows.iter().map(|i| &pending[*i]).collect::<Vec<_>>());
        let check = pending[rows[0]].failure.key.check.to_string();
        let ops = vec![Operation::Comment {
            id: id.clone(),
            text: body,
        }];
        apply(&mut tx, UPKEEP, &check, ops, now)?;
        for i in rows {
            pending[i].owner = Some(parse_ticket(&id)?);
            pending[i].open_for = None;
        }
        filed.push(Filed {
            ticket: id,
            change: Change::Commented,
        });
    }
    for sweep in sweeps.into_values().filter(|s| !s.rows.is_empty()) {
        filed.extend(own(&mut tx, &mut pending, sweep, now)?);
    }
    settle_passes(&mut tx, &prior, &pending, now)?;
    if pending != prior {
        save_repairs(&tx, &pending)?;
    }
    tx.commit()?;
    Ok(filed)
}

/// The failures of one sweep that need a dedicated owner, and the dedicated
/// tickets its rows already name.
#[derive(Default)]
struct Sweep {
    /// A dedicated ticket that already owns another failure of this sweep and
    /// is not closed. New failures join it.
    open: Option<TicketId>,
    /// A closed dedicated ticket that owned one of `rows` before. It is
    /// reopened, so a retry keeps the ticket its earlier failures had.
    closed: Option<TicketId>,
    /// A dedicated ticket a worker closed while it was open for this sweep's
    /// master. Its own failures stay closed, but a failure the worker has not
    /// seen reopens it rather than filing a second ticket for the sweep.
    judged: Option<TicketId>,
    /// Indexes into the pending rows.
    rows: Vec<usize>,
}

fn sweep_key(row: &Repair) -> (String, String, String) {
    (
        row.failure.key.check.family().to_owned(),
        row.platform.as_str().to_owned(),
        row.target.to_string(),
    )
}

enum Need {
    /// A verified fix covers the row.
    Nothing,
    /// The row's owner is not closed and keeps it.
    Kept(TicketId),
    /// A worker closed the row's dedicated ticket while it was open for this
    /// same master, so the row stays with that closed ticket.
    Judged(TicketId),
    /// An open regression or release train repair owns the check.
    Active(String),
    /// The row needs a dedicated ticket: the closed one it had, if any.
    Dedicated(Option<TicketId>),
}

fn classify(tx: &Transaction<'_>, row: &mut Repair, owner: Option<Ticket>) -> Result<Need> {
    if let Some(ticket) = owner.as_ref().filter(|t| t.status != Status::Closed) {
        row.fix = None;
        return Ok(if dedicated(ticket) {
            row.open_for = Some(row.target.clone());
            Need::Kept(ticket.id.clone())
        } else {
            Need::Nothing
        });
    }
    if let Some((id, fix)) = verified_repair(tx, row)? {
        row.owner = Some(id);
        row.fix = Some(fix);
        row.open_for = None;
        return Ok(Need::Nothing);
    }
    row.fix = None;
    // The sweep keeps failing at a held-back master until a fix is promoted.
    // Reopening the ticket a worker closed without landing for that same
    // master would hand the same failure to worker after worker. A failure at
    // another master reopens it. A close that landed a fix proving only some
    // of the ticket's checks reopens it for the rest.
    if let Some(ticket) = owner.as_ref().filter(|t| dedicated(t))
        && ticket.landed_at.is_none()
        && row.open_for.as_ref() == Some(&row.target)
    {
        return Ok(Need::Judged(ticket.id.clone()));
    }
    if let Some(id) = active_owner(tx, row)? {
        return Ok(Need::Active(id));
    }
    Ok(Need::Dedicated(
        owner.filter(dedicated).map(|ticket| ticket.id),
    ))
}

/// Gives every failure in `sweep` one dedicated owner: the open one, the
/// closed one reopened, or a new ticket when the hourly allowance has room.
fn own(
    tx: &mut Transaction<'_>,
    pending: &mut [Repair],
    sweep: Sweep,
    now: Timestamp,
) -> Result<Option<Filed>> {
    let rows: Vec<&Repair> = sweep.rows.iter().map(|i| &pending[*i]).collect();
    let first = rows[0];
    let check = first.failure.key.check.to_string();
    let names: Vec<String> = rows
        .iter()
        .map(|r| r.failure.key.check.to_string())
        .collect();
    let body = evidence(&rows);
    let existing = sweep
        .open
        .clone()
        .or(sweep.closed.clone())
        .or(sweep.judged.clone());
    let (ops, change) = if let Some(id) = existing {
        let ticket = tickets::load(tx, id.as_str())?
            .ok_or_else(|| StoreError::Invalid(format!("{id} is missing")))?;
        let id = id.to_string();
        let mut checks = strings(&ticket, CHECKS_KEY);
        for name in names {
            if !checks.contains(&name) {
                checks.push(name);
            }
        }
        let title = title(first, &checks);
        let update = Operation::Update {
            id: id.clone(),
            set: (ticket.title != title).then(|| TicketFields {
                title: Some(title),
                ..TicketFields::default()
            }),
            add_labels: Vec::new(),
            remove_labels: Vec::new(),
            set_meta: [(CHECKS_KEY.into(), serde_json::json!(checks))].into(),
            unset_meta: Vec::new(),
        };
        let comment = Operation::Comment {
            id: id.clone(),
            text: body,
        };
        if sweep.open.is_some() {
            (vec![update, comment], Change::Updated)
        } else {
            let columns = ["session", "tree", "machine", "claimed_at", "provider"]
                .map(|column| (column, Value::Null));
            set_columns(tx, &id, UPKEEP.actor, &columns, now)?;
            (
                vec![Operation::Reopen { id }, update, comment],
                Change::Reopened,
            )
        }
    } else {
        // Commit earlier owners and let upkeep retry this sweep when the
        // hourly filing allowance has room again.
        if automatic::recent_roots(tx, now)?.len() >= automatic::ROOTS_PER_HOUR {
            return Ok(None);
        }
        let fields = TicketFields {
            title: Some(title(first, &names)),
            body: Some(body),
            ticket_type: Some(TicketType::Bug),
            status: Some(Status::Open),
            priority: Some(0),
            needs_os: Some(Some(first.platform)),
            metadata: Some([(CHECKS_KEY.into(), serde_json::json!(names))].into()),
            labels: Some(vec![
                HUB_LABEL.into(),
                LABEL.into(),
                "tier:high".into(),
                format!("check:{}", first.failure.key.check.family()),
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
    let ticket = apply(tx, UPKEEP, &check, ops, now)?.expect("a repair has an operation");
    let owner = parse_ticket(&ticket)?;
    for i in sweep.rows {
        pending[i].owner = Some(owner.clone());
        pending[i].open_for = Some(pending[i].target.clone());
    }
    Ok(Some(Filed { ticket, change }))
}

fn strings(ticket: &Ticket, key: &str) -> Vec<String> {
    ticket
        .metadata
        .get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect()
}

fn title(row: &Repair, checks: &[String]) -> String {
    let platform = row.platform.as_str();
    match checks {
        [check] => format!("Repair {check} on {platform}"),
        _ => format!(
            "Repair {} {} checks on {platform}",
            checks.len(),
            row.failure.key.check.family()
        ),
    }
}

/// How many distinct failure outputs a ticket body or comment quotes. Checks
/// that fail the same way print the same output, and a few outputs are
/// enough to start from; the rest are one rerun away.
const EVIDENCE: usize = 3;

/// What failed, for rows from one sweep: every name, and the first few
/// distinct outputs.
fn evidence(rows: &[&Repair]) -> String {
    let first = rows[0];
    let platform = first.platform.as_str();
    let target = &first.target;
    if let [row] = rows {
        let check = &row.failure.key.check;
        return format!(
            "The native sweep failed `{check}` on {platform} at master `{target}`. Run `ignite test {check} --rerun` on {platform}. Repair or revert the cause and verify the check passes.\n\n{}",
            row.failure.output
        );
    }
    let mut text = format!(
        "The native sweep of `{}` failed {} checks on {platform} at master `{target}`. Run `ignite test <check> --rerun` on {platform} for any of them. Repair or revert the causes and verify every check passes.\n\n",
        first.failure.key.check.family(),
        rows.len()
    );
    let mut outputs: Vec<(&str, Vec<&str>)> = Vec::new();
    for row in rows {
        let check = row.failure.key.check.as_str();
        let _ = writeln!(text, "- `{check}`");
        let output = row.failure.output.as_str();
        match outputs.iter_mut().find(|(seen, _)| *seen == output) {
            Some((_, checks)) => checks.push(check),
            None => outputs.push((output, vec![check])),
        }
    }
    for (output, checks) in outputs.iter().take(EVIDENCE) {
        let others = match checks.len() - 1 {
            0 => String::new(),
            1 => " and 1 other check".to_owned(),
            n => format!(" and {n} other checks"),
        };
        let _ = write!(text, "\nOutput of `{}`{others}:\n\n{output}\n", checks[0]);
    }
    if outputs.len() > EVIDENCE {
        let _ = write!(
            text,
            "\n{} other outputs are left out. Rerun a check to see its own.\n",
            outputs.len() - EVIDENCE
        );
    }
    text
}

/// Closes a dedicated ticket once the sweep has passed every check it owns.
/// A pass of some of its checks only comments, since the rest still need it.
fn settle_passes(
    tx: &mut Transaction<'_>,
    prior: &[Repair],
    pending: &[Repair],
    now: Timestamp,
) -> Result<()> {
    let outstanding: BTreeSet<&TicketId> =
        pending.iter().filter_map(|r| r.owner.as_ref()).collect();
    let mut passed: BTreeMap<&TicketId, Vec<&Repair>> = BTreeMap::new();
    for row in prior.iter().filter(|r| r.passed.is_some()) {
        if let Some(owner) = &row.owner {
            passed.entry(owner).or_default().push(row);
        }
    }
    for (owner, rows) in passed {
        let Some(ticket) = tickets::load(tx, owner.as_str())?
            .filter(|t| dedicated(t) && t.status != Status::Closed)
        else {
            continue;
        };
        let id = ticket.id.to_string();
        let names: Vec<String> = rows
            .iter()
            .map(|r| format!("`{}`", r.failure.key.check))
            .collect();
        let first = rows[0];
        let mut reason = format!(
            "The native sweep passed {} on {} at {}.",
            names.join(", "),
            first.platform.as_str(),
            first.passed.as_ref().expect("a passed row")
        );
        let op = if outstanding.contains(owner) {
            reason.push_str(" Other checks on this ticket still fail, so it stays open.");
            Operation::Comment { id, text: reason }
        } else if ticket.status == Status::InProgress {
            Operation::Comment { id, text: reason }
        } else {
            fleet::release_reservation(tx, &id)?;
            Operation::Close {
                id,
                reason,
                include_ready: false,
            }
        };
        apply(tx, UPKEEP, first.failure.key.check.as_str(), vec![op], now)?;
    }
    Ok(())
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
