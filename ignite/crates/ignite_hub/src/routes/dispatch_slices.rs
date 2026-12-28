//! A slice has one worker reservation and one primary ticket. Keep its
//! companions assigned but open so capacity and agent time count once.
//! A saved branch keeps the assignments until its next capable worker.

use super::{
    Claim, Connection, Landed, Response, Status, TicketBrief, Timestamp, Transaction, Value,
    conflict, load, queue, set_columns, sql_failure, store_failure,
};
use ignite_core::dispatch::SliceMember;
use ignite_core::ids::CloudSessionId;
use ignite_core::protocol::tickets::LandedWork;
use ignite_store::hub::slices;
use ignite_store::hub::train::repairs::{self, Target};
use rusqlite::{OptionalExtension, params};
use serde_json::json;

fn members(conn: &Connection, leader: &str) -> Result<Vec<SliceMember>, Response> {
    slices::members(conn, leader).map_err(|e| store_failure(&e))
}

pub(super) fn briefs(conn: &Connection, id: &str) -> Result<Vec<TicketBrief>, Response> {
    members(conn, id)?
        .iter()
        .skip(1)
        .map(|m| brief(conn, m.ticket.as_str()))
        .collect()
}

pub(super) fn assign(
    tx: &Transaction,
    claim: &Claim,
    offer: Option<queue::bundle::Offer>,
    accepts: bool,
    now: Timestamp,
) -> Result<(), Response> {
    let id = claim.ticket.as_str();
    let mut group = members(tx, id)?;
    if !group.is_empty() && !accepts {
        return Err(conflict(
            "The saved branch needs a worker with bundle support",
            None,
        ));
    }
    if group.is_empty() {
        let Some(offer) = offer else {
            return Ok(());
        };
        if !offer.current(tx).map_err(|e| store_failure(&e))? {
            return Ok(());
        }
        group = offer.members;
        for (i, member) in group.iter().enumerate() {
            tx.execute(
                "INSERT INTO dispatch_slices(leader,member,position,files) VALUES(?1,?2,?3,?4)",
                params![
                    id,
                    member.ticket.as_str(),
                    i64::try_from(i).expect("bounded slice"),
                    json!(member.files).to_string()
                ],
            )
            .map_err(sql_failure)?;
        }
    }
    for member in &group[1..] {
        let held = load(tx, member.ticket.as_str())?;
        if held.status != Status::Open {
            return Err(conflict(
                "A companion has changed since this bundle was saved",
                Some(&held),
            ));
        }
        set_columns(
            tx,
            held.id.as_str(),
            claim.session.as_str(),
            &[
                ("assignee", json!(claim.session)),
                ("session", json!(claim.session)),
                ("tree", json!(claim.tree)),
                ("machine", json!(claim.machine)),
                ("claimed_at", json!(now)),
            ],
            now,
        )
        .map_err(|e| store_failure(&e))?;
    }
    Ok(())
}

/// A companion lands or is given back only with its leading ticket. Releasing or
/// closing it alone would leave its bundle row behind, which keeps every other
/// worker from claiming it and makes the leader's own release or landing fail.
pub(super) fn refuse_companion(conn: &Connection, id: &str) -> Result<(), Response> {
    match slices::leader_of(conn, id).map_err(|e| store_failure(&e))? {
        Some(leader) => Err(conflict(
            &format!(
                "{id} is part of the bundle led by {leader}. Release or close {leader} instead."
            ),
            None,
        )),
        None => Ok(()),
    }
}

pub(super) fn release(
    conn: &Connection,
    id: &str,
    session: &str,
    now: Timestamp,
) -> Result<(), Response> {
    for member in members(conn, id)?.iter().skip(1) {
        let ticket = load(conn, member.ticket.as_str())?;
        if ticket.assignee.as_deref() != Some(session) {
            return Err(conflict("The companion has another owner", Some(&ticket)));
        }
        let clear = ["assignee", "session", "tree", "machine", "claimed_at"]
            .map(|column| (column, Value::Null));
        set_columns(conn, ticket.id.as_str(), session, &clear, now)
            .map_err(|e| store_failure(&e))?;
    }
    conn.execute("DELETE FROM dispatch_slices WHERE leader=?1", [id])
        .map_err(sql_failure)?;
    Ok(())
}

fn part(landed: &Landed, index: usize) -> Landed {
    let mut one = landed.clone();
    let member = &landed.work.bundle[index];
    one.ticket = member.ticket.clone();
    one.work = LandedWork {
        files: member.files.clone(),
        commits: vec![landed.work.commits[index].clone()],
        bundle: Vec::new(),
        ..landed.work.clone()
    };
    one
}

pub(super) fn primary(landed: &Landed) -> LandedWork {
    if landed.work.bundle.is_empty() || landed.work.commits.is_empty() {
        landed.work.clone()
    } else {
        part(landed, 0).work
    }
}

pub(super) fn complete(
    tx: &mut Transaction,
    landed: &Landed,
    now: Timestamp,
    test_paths: &[String],
) -> Result<LandedWork, Response> {
    let id = landed.ticket.as_str();
    let expected = members(tx, id)?;
    let actual = &landed.work.bundle;
    for ticket in std::iter::once(&landed.ticket).chain(expected.iter().map(|m| &m.ticket)) {
        if !repairs::target(tx, ticket)
            .map_err(|e| store_failure(&e))?
            .ordinary()
        {
            return Err(conflict(
                "A train repair cannot receive a staging receipt",
                None,
            ));
        }
    }
    if expected.is_empty() && actual.is_empty() {
        return Ok(landed.work.clone());
    }
    if !ignite_core::dispatch::valid_bundle(
        &expected,
        actual,
        &landed.work.commits,
        &landed.work.files,
    ) {
        return Err(conflict(
            "A bundle needs one matching commit for every claimed task",
            None,
        ));
    }
    for (i, member) in actual.iter().enumerate().skip(1) {
        let ticket = load(tx, member.ticket.as_str())?;
        if ticket.status != Status::Open
            || ticket.assignee.as_deref() != Some(landed.session.as_str())
            || ticket.machine.as_ref() != Some(&landed.machine)
        {
            return Err(conflict(
                "A companion changed owners before landing",
                Some(&ticket),
            ));
        }
        let one = part(landed, i);
        set_columns(
            tx,
            member.ticket.as_str(),
            landed.session.as_str(),
            &[("landed", json!(one.work)), ("landed_at", json!(now))],
            now,
        )
        .map_err(|e| store_failure(&e))?;
        let fix = super::LandingFix {
            gate: std::collections::BTreeMap::new(),
            outcome: super::FixOutcome::classify(
                &one.work.files,
                test_paths,
                &landed.harness_files,
                &landed.test_only_files,
            ),
            commit: one.work.commits.last().cloned(),
            prior_commits: Vec::new(),
        };
        super::settle(tx, &one, now, &fix)?;
    }
    tx.execute("DELETE FROM dispatch_slices WHERE leader=?1", [id])
        .map_err(sql_failure)?;
    Ok(primary(landed))
}

use super::{SAVED_BRANCH, epic_design};
use ignite_core::protocol::hub::DependencyNote;
use ignite_store::hub::edges;
/// The ticket and what each ticket it depends on left behind.
pub(super) fn brief(conn: &Connection, id: &str) -> Result<TicketBrief, Response> {
    let ticket = load(conn, id)?;
    let mut needs = Vec::new();
    for edge in edges::from(conn, id).map_err(|e| store_failure(&e))? {
        let dependency = load(conn, edge.dst.as_str())?;
        needs.push(DependencyNote {
            ticket: dependency.id,
            title: dependency.title,
            landed: dependency.landed,
            close_reason: dependency.close_reason,
        });
    }
    let saved_branch = ticket
        .metadata
        .get(SAVED_BRANCH)
        .and_then(Value::as_str)
        .map(str::to_owned);
    let last_release: Option<(String, String)> = conn
        .query_row(
            "SELECT author, text FROM comments WHERE ticket = ?1 AND text LIKE 'Released: %'
             ORDER BY n DESC LIMIT 1",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(sql_failure)?;
    let codex_handoff = last_release.and_then(|(author, text)| {
        let session = CloudSessionId::new(author).ok()?;
        let reason = text.strip_prefix("Released: ")?;
        session
            .is_codex_thread()
            .then(|| crate::routes::cloud::redact_text(reason))
    });
    let attachments = ignite_store::hub::attachments::list(conn, id);
    let repair_target = match repairs::target(conn, &ticket.id).map_err(|e| store_failure(&e))? {
        Target::Active(target) => Some(target),
        Target::Ordinary => None,
        Target::Inactive => {
            return Err(super::conflict(
                "This release repair is no longer active",
                Some(&ticket),
            ));
        }
    };
    Ok(TicketBrief {
        repair_target,
        companions: briefs(conn, id)?,
        epic_design: epic_design::for_ticket(conn, &ticket)?,
        ticket,
        needs,
        saved_branch,
        codex_handoff,
        attachments: attachments.map_err(|e| store_failure(&e))?,
    })
}

#[cfg(test)]
#[path = "dispatch_slice_tests.rs"]
mod tests;
