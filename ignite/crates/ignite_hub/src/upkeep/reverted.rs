//! Landings a tip round reverted because required checks failed (`POST /reverted`).
//!
//! - The ticket that landed the commits is reopened at priority 0, in one batch with its
//!   metadata [`KEY`] (the revert commit, the landed commits and the failing checks) and a
//!   comment that gives the check, its output and the command that applies the work again. The
//!   daemon's dispatcher offers it to the worker whose last ticket it was.
//! - Commits that no landing recorded get a new priority 0 ticket with the same text.
//! - A second report of the same revert commit changes nothing.
//! - Each session holding a ticket that depends on the reopened one is told, with the
//!   mechanism `ignite tell` uses, to release it: the reopened ticket is live again, so the
//!   dependent ticket waits for it, and its code is gone from the tip.
//! - A landing of the ticket clears the metadata only when it applies the reverted work again
//!   (`Landed::restores_revert`); any other landing leaves the ticket open, released, with the
//!   metadata kept (`routes::dispatch::landed`). `ignite close --abandon-reverted` clears it too.

use std::collections::BTreeMap;

use ignite_core::ids::TicketId;
use ignite_core::tipround::shared::train::{BranchDisposition, Disposition, LandingGroup};
use ignite_store::hub::train;
use rusqlite::{Connection, Transaction, params};
use serde_json::{Value, json};

use ignite_core::protocol::hub::Reverted;
use ignite_core::protocol::reverted::Mark;
use ignite_core::protocol::tickets::{
    BatchRequest, EdgeKind, Operation, REVERTED_KEY, Status, Ticket, TicketFields, TicketType,
};
use ignite_core::time::Timestamp;
use ignite_core::tipround::CulpritSearch;
use ignite_store::hub::batch::{self, BatchOutcome};
use ignite_store::hub::{edges, tickets};
use ignite_store::{Result, StoreError};

use super::culprit_affinity;
use super::filing::{self, Author};
use super::regressions::OUTPUT_LINES;

pub use ignite_core::protocol::tickets::REVERTED_KEY as KEY;

/// The ticket metadata key that holds the number of the comment `ignite tell` delivers.
const TELL_KEY: &str = "tell";

/// Reverting the shared revert would restore other tickets' changes too.
fn is_range(report: &Reverted) -> bool {
    matches!(
        report.search,
        CulpritSearch::EndedEarly {
            candidates: 2..,
            ..
        }
    )
}

/// Reopens the ticket of a reverted landing, or files a new ticket for commits no landing
/// recorded. Returns the ticket.
pub fn file(
    conn: &mut Connection,
    author: Author,
    report: &Reverted,
    now: Timestamp,
) -> Result<String> {
    let revert = report.revert.to_string();
    let range = is_range(report);
    let text = details(report, range);
    let mut ops = Vec::new();
    let existing = match &report.ticket {
        None => None,
        Some(id) => {
            let ticket = tickets::load(conn, id.as_str())?
                .ok_or_else(|| StoreError::Rejected(format!("no ticket {id}")))?;
            let repeated = ticket
                .metadata
                .get(KEY)
                .and_then(|v| v.get("revert"))
                .and_then(Value::as_str)
                == Some(revert.as_str());
            if repeated {
                return Ok(ticket.id.to_string());
            }
            Some(ticket)
        }
    };
    let meta = json!({
        "revert": revert,
        "range": range,
        "landed": report.landed.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "checks": report.checks.iter().map(ToString::to_string).collect::<Vec<_>>(),
    });
    match &existing {
        Some(ticket) => {
            ops = reopen(conn, ticket, meta, text)?;
            let checks = report
                .checks
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ");
            let message = format!(
                "{} was reverted because checks failed at the tip ({checks}). Release this ticket with `ignite release`. It is handed out again when {} lands.",
                ticket.id, ticket.id
            );
            ops.extend(tell_dependents(conn, ticket.id.as_str(), &message)?);
        }
        None => ops.push(Operation::Create {
            fields: TicketFields {
                title: Some(format!(
                    "Reverted: {}",
                    report
                        .checks
                        .first()
                        .map(ToString::to_string)
                        .unwrap_or_default()
                )),
                // Released at once, like a regression: the tip is already reverted, and the
                // work waits for whoever picks this up.
                status: Some(Status::Open),
                body: Some(text),
                ticket_type: Some(TicketType::Bug),
                priority: Some(0),
                labels: Some(
                    std::iter::once("reverted".to_owned())
                        .chain(filing::origin(conn, author.machine)?)
                        .collect(),
                ),
                metadata: Some(BTreeMap::from([(KEY.to_owned(), meta)])),
                ..TicketFields::default()
            },
            parent: None,
            deps: Vec::new(),
            request_key: Some(match report.landed.first() {
                Some(first) if range => format!("reverted:{revert}:{first}"),
                _ => format!("reverted:{revert}"),
            }),
        }),
    }
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops,
    };
    match batch::apply_automatic(conn, &request, author.actor, author.machine, now)? {
        BatchOutcome::Applied(reply) => Ok(existing.map_or_else(
            || reply.results[0].id.to_string(),
            |ticket| ticket.id.to_string(),
        )),
        BatchOutcome::Conflict(conflict) => Err(StoreError::Rejected(format!(
            "filing the revert of {revert} conflicted at operation {}",
            conflict.failed
        ))),
    }
}

/// The ticket text: that the work is no longer on the tip, what happened, where, the end of the
/// output and how to get the work back.
fn details(report: &Reverted, range: bool) -> String {
    let checks: Vec<String> = report.checks.iter().map(ToString::to_string).collect();
    let landed: Vec<String> = report.landed.iter().map(ToString::to_string).collect();
    let mark = Mark {
        revert: report.revert.clone(),
        range,
        landed: report.landed.clone(),
        retained: false,
    };
    let lines: Vec<&str> = report.output.lines().collect();
    let tail = lines[lines.len().saturating_sub(OUTPUT_LINES)..].join("\n");
    format!(
        "{opening}\n\n\
         A tip round reverted this landing: checks failed at the tip ({checks}).\n\
         culprit: {search}\n\
         landed {landed}\n\
         reverted by {revert}, found on {machine}\n\
         rerun: ignite test {first}\n\n\
         output (last {OUTPUT_LINES} lines):\n{tail}\n\n\
         apply your work again with: {restore}",
        opening = mark.opening(),
        checks = checks.join(", "),
        search = report.search.words(),
        landed = landed.join(", "),
        revert = report.revert,
        machine = report.machine,
        first = checks.first().map_or("", String::as_str),
        restore = mark.restore_command(),
    )
}

/// The operations that tell the session holding each ticket that depends on `reverted` to
/// release it: a comment, and the `tell` metadata key set to its number, which the dispatcher
/// of the holding machine delivers (see `ignite tell`).
fn tell_dependents(conn: &Connection, reverted: &str, message: &str) -> Result<Vec<Operation>> {
    let mut select = conn.prepare("SELECT src, kind FROM edges WHERE dst = ?1 ORDER BY src")?;
    let sources = select
        .query_map(params![reverted], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut ops = Vec::new();
    for (src, kind) in sources {
        if [
            edges::kind_name(EdgeKind::Related),
            edges::kind_name(EdgeKind::DiscoveredFrom),
        ]
        .contains(&kind.as_str())
        {
            continue;
        }
        let Some(dependent) = tickets::load(conn, &src)? else {
            continue;
        };
        if dependent.status != Status::InProgress || dependent.assignee.is_none() {
            continue;
        }
        let n: i64 = conn.query_row(
            "SELECT COALESCE(MAX(n), 0) + 1 FROM comments WHERE ticket = ?1",
            params![src],
            |row| row.get(0),
        )?;
        ops.push(Operation::Comment {
            id: src.clone(),
            text: message.into(),
        });
        ops.push(Operation::Update {
            id: src,
            set: None,
            add_labels: Vec::new(),
            remove_labels: Vec::new(),
            set_meta: BTreeMap::from([(TELL_KEY.to_owned(), json!(n))]),
            unset_meta: Vec::new(),
        });
    }
    Ok(ops)
}

fn reopen(conn: &Connection, ticket: &Ticket, meta: Value, text: String) -> Result<Vec<Operation>> {
    let mut ops = Vec::new();
    let id = ticket.id.to_string();
    let pin = culprit_affinity::for_repair(conn, ticket, Some(ticket), ticket.needs_os, false)?;
    let mut set_meta = BTreeMap::from([(REVERTED_KEY.to_owned(), meta)]);
    let (add_labels, remove_labels, unset_meta) =
        culprit_affinity::update(ticket, pin, &mut set_meta);
    ops.push(Operation::Reopen { id: id.clone() });
    ops.push(Operation::Update {
        id: id.clone(),
        set: Some(TicketFields {
            priority: Some(0),
            assignee: Some(None),
            ..TicketFields::default()
        }),
        add_labels,
        remove_labels,
        set_meta,
        unset_meta,
    });
    ops.push(Operation::Comment {
        id: id.clone(),
        text,
    });
    Ok(ops)
}

/// Settle each receipt once. A retry sees the staging ticket as its owner
/// instead of the temporary train repair. Both decisions commit together.
pub fn handoff(tx: &mut Transaction<'_>, now: Timestamp) -> Result<()> {
    let Some(record) = train::status(tx)?.active else {
        return Ok(());
    };
    let id = record.pin.train;
    let owners = train::repairs::owners(tx, id)?;
    let groups = train::groups(tx, id)?;
    let decisions = train::dispositions(tx, id)?;
    for group in &groups {
        let Some(d) = decisions.iter().find(|d| {
            d.source == group.receipt
                && matches!(
                    d.staging,
                    BranchDisposition::Retained | BranchDisposition::Removed(_)
                )
                && owners.iter().any(|(owner, _)| *owner == d.owner)
        }) else {
            continue;
        };
        let owner = file_deferred(tx, group, d, now)?;
        train::restoration::transfer(tx, d, owner)?;
        super::train_repairs::close(
            tx,
            &d.owner,
            "The train excluded this work. The staging repair now owns it.",
            now,
        )?;
    }
    Ok(())
}

fn file_deferred(
    tx: &mut Transaction<'_>,
    group: &LandingGroup,
    d: &Disposition,
    now: Timestamp,
) -> Result<TicketId> {
    let (id, _) = group
        .tickets
        .first()
        .ok_or_else(|| StoreError::Rejected("a deferred group has no ticket".into()))?;
    let retained = d.staging == BranchDisposition::Retained;
    let revert = match &d.staging {
        BranchDisposition::Removed(commit) => commit,
        _ => match &d.train {
            BranchDisposition::Removed(commit) => commit,
            _ => {
                return Err(StoreError::Rejected(
                    "the train has not excluded this landing".into(),
                ));
            }
        },
    };
    let authors = super::train_repairs::original_authors(tx, group)?;
    let checks: Vec<_> = d.evidence.iter().map(|k| k.check.to_string()).collect();
    let meta = json!({
        "revert":revert, "range":true, "landed":group.commits, "checks":checks,
        "retained":retained, "group":group, "authors":authors, "decision": d,
    });
    let instruction = if retained {
        "The change remains on staging. Repair it in place.".to_owned()
    } else {
        let commits = group
            .commits
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(" ");
        format!(
            "Restore this group on staging with `git cherry-pick -x {commits}` and fix the failure."
        )
    };
    let text = format!(
        "Release train {} excluded landing {} after {} failed. {instruction} Run `ignite test {}` before landing.",
        d.pin.train.0,
        d.source,
        checks.join(", "),
        checks.join(" ")
    );
    let ticket = tickets::load(tx, id.as_str())?;
    let mut ops = if let Some(original) = ticket.filter(|t| {
        t.status == Status::Closed
            && t.landed
                .as_ref()
                .is_some_and(|w| w.commits.iter().any(|c| group.commits.contains(c)))
    }) {
        reopen(tx, &original, meta, text)?
    } else {
        // A subsequent claim or landing owns its own transcript and saved work.
        vec![Operation::Create {
            fields: TicketFields {
                title: Some(format!("Repair deferred landing {}", d.source)),
                status: Some(Status::Open),
                body: Some(text),
                ticket_type: Some(TicketType::Bug),
                priority: Some(0),
                labels: Some(vec![filing::HUB_LABEL.into(), "tier:high".into()]),
                metadata: Some(BTreeMap::from([(KEY.to_owned(), meta)])),
                ..TicketFields::default()
            },
            parent: None,
            deps: Vec::new(),
            request_key: Some(format!("deferred:{}:{}", d.pin.train.0, d.source)),
        }]
    };
    for (member, _) in &group.tickets {
        let message = if retained {
            format!(
                "The release train excluded {member}. Its code remains on staging while the author repairs it."
            )
        } else {
            format!(
                "The release train removed {member} from staging. Release this ticket with `ignite release` until the repair lands."
            )
        };
        ops.extend(tell_dependents(tx, member.as_str(), &message)?);
    }
    let request = BatchRequest {
        preconditions: vec![],
        ops,
    };
    let author = filing::UPKEEP;
    match batch::apply_automatic_in(tx, &request, author.actor, author.machine, now)? {
        BatchOutcome::Applied(reply) => Ok(reply.results[0].id.clone()),
        BatchOutcome::Conflict(_) => {
            Err(StoreError::Rejected("the deferred repair changed".into()))
        }
    }
}
