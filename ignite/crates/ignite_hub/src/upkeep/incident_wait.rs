//! A released incident still owns the stall while the verifier checks a repair.
//! A release deadline is a snapshot. Read the current pin before handing out a
//! worker or taking a build slot away from another ticket.

use super::{UPKEEP, report};
use ignite_core::ids::CheckName;
use ignite_core::protocol::tickets::{BatchRequest, Operation, Status, Ticket, TicketFields};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::{Obstacle, failed, missing_result};
use ignite_store::Result;
use ignite_store::hub::{
    batch,
    incidents::{self, Incident},
    tips,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use std::collections::BTreeSet;

const VERIFYING: &str = "the remaining candidate checks";

pub(crate) fn parked(conn: &Connection, ticket: &Ticket, now: Timestamp) -> Result<bool> {
    if ticket.status != Status::Open
        || !ticket.metadata.contains_key("candidate_incident")
        || ticket
            .metadata
            .contains_key(crate::routes::dispatch::SAVED_FILES)
        || ticket.metadata.contains_key("landing_retry")
    {
        return Ok(false);
    }
    // A new filing or a reopened ticket still gets its first investigation.
    // Later edits to the diagnosis do not change the release in history.
    let released: bool = conn.query_row(
        "SELECT coalesce((SELECT json_extract(change,'$.status[0]')='in_progress'
            FROM history WHERE ticket=?1 AND json_type(change,'$.status[1]')='text'
            ORDER BY seq DESC LIMIT 1),0)",
        [ticket.id.as_str()],
        |row| row.get(0),
    )?;
    if !released {
        return Ok(false);
    }
    let Some(mut issue) = incidents::current(conn)?
        .filter(|issue| issue.view.ticket.as_deref() == Some(ticket.id.as_str()))
    else {
        return Ok(false);
    };
    let deadline = issue.view.deadline;
    incidents::observe_progress(conn, &mut issue, now)?;
    Ok(progress(conn, &mut issue, now, deadline)?.verifying)
}

#[derive(Default)]
pub(super) struct Progress {
    verifying: bool,
    pub waiting: BTreeSet<CheckName>,
}

pub(super) fn refresh(conn: &Connection, issue: &mut Incident, now: Timestamp) -> Result<Progress> {
    let deadline = issue.view.deadline;
    incidents::observe_results(conn, issue, now)?;
    let progress = progress(conn, issue, now, deadline)?;
    if progress.verifying {
        issue.view.resource = VERIFYING.into();
        issue.view.next_action = "Verify the remaining candidate checks.".into();
    } else if issue.view.resource == VERIFYING && now >= issue.view.deadline {
        issue.view.resource = "a stalled candidate verifier".into();
        issue.view.next_action = "Inspect the verifier and retry abandoned work.".into();
    }
    Ok(progress)
}

/// Only retire failures from the previous round. A partial report from a
/// peer or a new failed result on this pin takes precedence over old passes.
fn progress(
    conn: &Connection,
    issue: &mut Incident,
    now: Timestamp,
    previous_deadline: Timestamp,
) -> Result<Progress> {
    // The store sets running in the same transaction that pins a commit
    // and clears it when the last peer releases that pin.
    let v = &issue.view;
    if !issue.running
        || now >= v.deadline
        || v.green_broken_at.is_some()
        || tips::candidate(conn)?.is_none_or(|tip| tip.commit != v.candidate)
    {
        return Ok(Progress::default());
    }
    let pending = issue
        .pending_obstacles()
        .iter()
        .find(|block| actionable(block));
    let failures = tips::failures_at(conn, v.candidate.as_str())?;
    let observed = tips::candidate_failures(conn)?;
    if let Some(check) = pending.map(|block| &block.check).or_else(|| {
        failures
            .iter()
            .chain(&observed)
            .flat_map(|f| &f.checks)
            .next()
            .map(|key| &key.check)
    }) {
        issue.view.resource = format!("a failure of {check} on the current candidate");
        issue.view.next_action = "Check the current failure and its repair ticket.".into();
        return Ok(Progress::default());
    }

    // A new pin inherits the previous deadline. An unrelated result arriving
    // after that deadline cannot by itself justify waiting for an unproven fix.
    let timely = v.last_evidence_at < previous_deadline;
    let mut progress = Progress::default();
    let mut blocked = false;
    let mut remaining = Vec::new();
    for block in std::mem::take(&mut issue.view.obstacles) {
        if actionable(&block) {
            match verdict(conn, issue, &block, now)? {
                Verdict::Passed => continue,
                Verdict::Waiting if timely => {
                    progress.waiting.insert(block.check.clone());
                }
                _ => blocked = true,
            }
        }
        remaining.push(block);
    }
    issue.view.obstacles = remaining;
    progress.verifying = !blocked
        && (issue.view.last_evidence_at > issue.pinned_at() || !progress.waiting.is_empty());
    Ok(progress)
}

fn actionable(block: &Obstacle) -> bool {
    block.broken_green
        || (block.repair.is_none()
            && !missing_result(&block.cause)
            && !incidents::is_transient_unreported(block))
}

enum Verdict {
    Passed,
    Waiting,
    Blocked,
}

/// The cache identifies a check and platform. Its command record identifies
/// the commit. Neither a different check in the same batch nor a passing
/// batch on a sibling branch proves this repair reached the selected pin.
fn verdict(
    conn: &Connection,
    issue: &Incident,
    block: &Obstacle,
    now: Timestamp,
) -> Result<Verdict> {
    if block.broken_green || !(block.infrastructure || failed(&block.cause)) {
        return Ok(Verdict::Blocked);
    }
    let check = block.check.as_str();
    let repair: Option<(Option<String>, Option<String>)> = conn
        .prepare_cached(
            "SELECT r.platform, json_extract(t.landed, '$.commits[#-1]')
         FROM regressions r JOIN tickets t ON t.id=r.ticket
         WHERE r.check_name=?1 AND t.status='closed'",
        )?
        .query_row([check], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()?;
    let (platform, fix) = repair.unwrap_or_default();
    if fix.as_ref().is_some_and(|sha| !issue.includes_repair(sha)) {
        return Ok(Verdict::Blocked);
    }
    let mut query = conn.prepare_cached(
        "SELECT p.outcome='pass' FROM results p JOIN records r ON r.id=p.record AND r.machine=p.machine
         LEFT JOIN machines m ON m.id=r.machine
         WHERE p.check_name=?1 AND r.commit_sha=?2 AND r.at>?3 AND r.at<=?4
           AND r.class='tip' AND r.verb IN ('tip','build') AND r.outcome IN ('pass','fail')
           AND coalesce(nullif(p.platform,''), m.os)=?5
           AND (?6 IS NULL OR m.name=?6 COLLATE NOCASE)
         ORDER BY r.at DESC,r.id DESC LIMIT 1"
    )?;
    let host = diagnostic_host(block);
    let mut missing = false;
    let mut has_failure = |os: &str| -> Result<bool> {
        let result: Option<bool> = query
            .query_row(
                params![
                    check,
                    issue.view.candidate.as_str(),
                    issue.pinned_at().to_string(),
                    now.to_string(),
                    os,
                    host
                ],
                |row| row.get(0),
            )
            .optional()?;
        missing |= result.is_none();
        Ok(result == Some(false))
    };
    // Older hubs did not retain the reporting platforms. Only a regression
    // with an explicit platform can identify the required result in that case.
    if let Some(required) = issue.failed_platforms(&block.check) {
        if let Some(os) = platform.filter(|os| !os.is_empty())
            && !required.iter().any(|p| p.as_str() == os)
        {
            return Ok(Verdict::Blocked);
        }
        for os in required {
            if has_failure(os.as_str())? {
                return Ok(Verdict::Blocked);
            }
        }
    } else if let Some(os) = platform.filter(|os| !os.is_empty()) {
        if has_failure(&os)? {
            return Ok(Verdict::Blocked);
        }
    } else {
        return Ok(Verdict::Blocked);
    }
    Ok(if !missing {
        Verdict::Passed
    } else if fix.is_some() && !block.infrastructure {
        Verdict::Waiting
    } else {
        Verdict::Blocked
    })
}

fn diagnostic_host(block: &Obstacle) -> Option<&str> {
    if !block.infrastructure {
        return None;
    }
    block.cause.rsplit_once(" on ")?.1.split_whitespace().next()
}

/// Refresh the generated report only when its diagnosis changes. A new
/// batch of results alone should not edit the ticket or reset its releases.
pub(super) fn refresh_ticket(
    tx: &mut Transaction<'_>,
    issue: &Incident,
    ticket: &Ticket,
    now: Timestamp,
) -> Result<()> {
    let Some(previous) = ticket.metadata.get("candidate_incident") else {
        return Ok(());
    };
    let v = &issue.view;
    let old = &previous["evidence"];
    if old["candidate"] == v.candidate.as_str()
        && old["resource"] == v.resource
        && old["next_action"] == v.next_action
        && old["empty_rounds"] == v.empty_rounds
        && old["obstacles"]
            .as_array()
            .is_some_and(|blocks| blocks.len() == v.obstacles.len())
    {
        return Ok(());
    }
    let mut remove_labels = Vec::new();
    if let Some(blocks) = old["obstacles"].as_array() {
        for value in blocks {
            if let Ok(block) = serde_json::from_value::<Obstacle>(value.clone())
                && let Some(host) = diagnostic_host(&block)
                && !v.obstacles.iter().any(|o| diagnostic_host(o) == Some(host))
            {
                let label = ignite_core::pins::machine_label(host);
                if ticket.labels.contains(&label) && !remove_labels.contains(&label) {
                    remove_labels.push(label);
                }
            }
        }
    }
    let fields = report(issue);
    let ops = vec![Operation::Update {
        id: ticket.id.to_string(),
        set: Some(TicketFields {
            title: fields.title,
            body: fields.body,
            ..TicketFields::default()
        }),
        add_labels: vec![],
        remove_labels,
        set_meta: fields.metadata.unwrap_or_default(),
        unset_meta: vec![],
    }];
    batch::apply_automatic_in(
        tx,
        &BatchRequest {
            preconditions: vec![],
            ops,
        },
        UPKEEP.actor,
        UPKEEP.machine,
        now,
    )?;
    Ok(())
}
