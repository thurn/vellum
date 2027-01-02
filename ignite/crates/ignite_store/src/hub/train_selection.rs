//! A poll supplies the staging range after master in integration order. Only
//! hub receipts select work. A push awaiting its landing report cannot enter
//! the cut as an unreported ancestor of a later receipt.

use crate::hub::train::safety::Cursor;
use ignite_core::config::Train;
use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::emergency::EmergencyScope;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{LandingGroup, Phase, Record, Settings};
use ignite_core::tipround::{AcceptedLanding, TrainDecision, TrainWindow, should_cut_train};
use rusqlite::Transaction;
use std::collections::{HashMap, HashSet};

use super::super::{State, parse, receipts};
use super::{Operation, meta, reject, train};
use crate::Result;

pub(super) use crate::hub::train::safety::CURSOR;

pub(crate) fn joined(tx: &Transaction<'_>) -> Result<Option<Commit>> {
    Ok(meta::get::<Cursor>(tx, CURSOR)?
        .and_then(|c| c.reconciled)
        .map(|(_, _, joined)| joined))
}

pub(super) fn reconciled(
    tx: &Transaction<'_>,
    master: &Commit,
    staging: &Commit,
    now: Timestamp,
) -> Result<()> {
    let mut cursor = meta::get::<Cursor>(tx, CURSOR)?.unwrap_or_default();
    cursor.reconciled = Some((now, master.clone(), staging.clone()));
    meta::put(tx, CURSOR, &cursor)
}

/// A promotion may have reached Git while its observation is still outstanding.
/// Without that intent, a push to master cannot explain divergent histories.
pub(super) fn require_shipped(
    tx: &Transaction<'_>,
    active: Option<&Record>,
    master: &Commit,
) -> Result<()> {
    let Some(record) = active else {
        return Err(reject("staging does not contain master"));
    };
    let authorized = record.phase == Phase::Reconciling
        || (record.phase == Phase::Promoting
            && train::unfinished(tx, record.pin.train)?.is_some_and(|effect| {
                effect.intent.operation == Operation::Promote && effect.intent.target == *master
            }));
    if !authorized || master != &record.pin.head {
        return Err(reject("master is not the shipped train head"));
    }
    Ok(())
}

pub(super) fn poll(
    tx: &Transaction<'_>,
    state: &mut State,
    master: &Commit,
    staging: &Commit,
    history: &[Commit],
    now: Timestamp,
) -> Result<()> {
    train::restoration::retire_held_if_replaced(tx, now)?;
    let active = train::status(tx)?.active;
    let previous_retired = active.is_none() && train::latest_retired(tx)?;
    let mut cursor = meta::get::<Cursor>(tx, CURSOR)?.unwrap_or_default();
    let settings = state.status.policy.train.as_ref().expect("train policy");
    // If nothing landed after the cut, the entire staging history can
    // already be in master even though staging lacks the train repairs.
    let at_cut = active
        .as_ref()
        .is_some_and(|r| staging == &r.cut && master == &r.pin.head);
    if (history.last().unwrap_or(master) != staging && !(history.is_empty() && at_cut))
        || history.contains(master)
        || history.iter().collect::<HashSet<_>>().len() != history.len()
    {
        return Err(reject("invalid staging range after master"));
    }
    let mut waiting = history;
    let mut merge = None;
    if let Some(record) = &active {
        if *master == record.expected_master {
            let Some(index) = history.iter().position(|c| c == &record.cut) else {
                // A slower host may have fetched staging before the winning cut.
                return Ok(());
            };
            waiting = &history[index + 1..];
        } else if *master != record.pin.head
            || !matches!(record.phase, Phase::Promoting | Phase::Reconciling)
        {
            return Err(reject("master changed outside the train"));
        }
    } else if let Some((_, base, joined)) = &cursor.reconciled {
        if master != base || (joined != base && !history.contains(joined)) {
            return Err(reject("the snapshot predates reconciliation"));
        }
        merge = Some(joined);
    }
    if state
        .status
        .latest_pending
        .as_ref()
        .is_some_and(|sha| sha != master && !waiting.contains(sha))
    {
        return Ok(());
    }
    let (pending, _) = receipts(tx, waiting)?;
    train::safety::track(tx, pending.iter().map(|receipt| &receipt.commit))?;
    state.status.waiting = pending.len();
    state.status.oldest_pending = pending.iter().map(|r| r.accepted_at).min();
    state.status.latest_pending = pending.last().map(|r| r.commit.clone());
    let freeze = crate::hub::emergency::in_force(tx, now)?
        .filter(|emergency| emergency.scope == EmergencyScope::Landings)
        .and_then(|emergency| emergency.until_master_holds);
    let urgent = match freeze {
        Some(since) => train::safety::urgent(tx, since, &pending)?,
        None => false,
    };
    let decision = decide(
        settings,
        &cursor,
        active.as_ref(),
        previous_retired,
        &pending,
        now,
        urgent,
    );
    match decision {
        TrainDecision::Busy { pending_boundary } => {
            if let (Some(record), Some(boundary)) = (active, pending_boundary) {
                train::remember_boundary(tx, &record.pin, boundary, now)?;
            }
            return Ok(());
        }
        TrainDecision::Wait { boundary } => cursor.boundary = Some(boundary),
        TrainDecision::Cut {
            boundary,
            cutoff,
            through,
        } => {
            let end = history
                .iter()
                .position(|sha| sha == &through)
                .expect("receipt in history");
            let mut cut = &through;
            if let Some(joined) = merge
                && let Some(index) = history.iter().position(|sha| sha == joined)
                && index > end
            {
                // Only the join itself descends from the shipped head. A receipt
                // past the cutoff before that join makes this slot ineligible.
                if index != end + 1 {
                    return Err(reject(
                        "the reconciled snapshot includes later staging work",
                    ));
                }
                cut = joined;
            }
            let count = pending
                .iter()
                .position(|r| r.commit == through)
                .expect("eligible receipt")
                + 1;
            let members = groups(tx, &history[..=end], &pending[..count], merge)?;
            train::held_budget::release(tx, &mut state.status.policy)?;
            train::start(tx, master, cutoff, cut, &members, now)?;
            state.status.waiting -= count;
            state.status.oldest_pending = pending[count..].iter().map(|r| r.accepted_at).min();
            state.status.latest_pending = pending[count..].last().map(|r| r.commit.clone());
            cursor.boundary = Some(boundary);
        }
        TrainDecision::Disabled => unreachable!("validated train settings"),
    }
    meta::put(tx, CURSOR, &cursor)
}

fn decide(
    settings: &Settings,
    cursor: &Cursor,
    active: Option<&Record>,
    previous_retired: bool,
    pending: &[AcceptedLanding],
    now: Timestamp,
    authorized_urgent: bool,
) -> TrainDecision {
    should_cut_train(
        &Train {
            enabled: true,
            interval_hours: settings.interval_hours,
            defer_after_minutes: settings.defer_after_minutes,
            switch_off_unattributed: settings.switch_off_unattributed,
            repair_after_verdicts: settings.repair_after_verdicts,
            repair_silent_minutes: settings.repair_silent_minutes,
            deadline_minutes: settings.deadline_minutes,
            ..Train::default()
        },
        now,
        TrainWindow {
            pending,
            last_handled_boundary: cursor.boundary,
            reconciled_at: cursor.reconciled.as_ref().map(|(at, _, _)| *at),
            busy: active.is_some(),
            activate: cursor.boundary.is_none() || previous_retired,
            authorized_urgent,
        },
    )
}

/// A bundle has one receipt but a separate landed ticket for each commit.
/// Snapshot the acceptance IDs and the dependencies between whole groups.
fn groups(
    tx: &Transaction<'_>,
    history: &[Commit],
    pending: &[AcceptedLanding],
    merge: Option<&Commit>,
) -> Result<Vec<LandingGroup>> {
    // Each commit's own landing, not the ticket's latest one: a ticket reopened after it
    // landed lands again, and its earlier commits keep the earlier landing's receipt.
    let owners: HashMap<_, _> = crate::hub::tips::landings(tx, history)?
        .into_iter()
        .map(|(c, at)| (c.commit, (c.ticket, at)))
        .collect();
    let mut ticket = tx.prepare("SELECT acceptance_id FROM tickets WHERE id=?1")?;
    let mut members = Vec::new();
    let mut by_ticket = HashMap::new();
    let mut commits = Vec::new();
    for sha in history {
        if Some(sha) == merge {
            continue;
        }
        commits.push(sha.clone());
        let receipt = &pending[members.len()];
        if sha != &receipt.commit {
            continue;
        }
        let mut tickets = Vec::new();
        for commit in &commits {
            if let Some((id, at)) = owners.get(commit) {
                if by_ticket.insert(id.clone(), members.len()) == Some(members.len()) {
                    continue;
                }
                let acceptance: Option<String> = ticket.query_row([id.as_str()], |r| r.get(0))?;
                if commit != sha && *at != receipt.accepted_at.to_string() {
                    return Err(reject("an earlier landing has no matching receipt"));
                }
                tickets.push((id.clone(), acceptance));
            } else if commit != sha {
                return Err(reject("a staging commit has no landing report"));
            }
        }
        members.push(LandingGroup {
            receipt: sha.clone(),
            accepted_at: receipt.accepted_at,
            commits: std::mem::take(&mut commits),
            tickets,
            dependents: Vec::new(),
        });
    }
    let mut edges = tx.prepare("SELECT dst FROM edges WHERE src=?1 AND kind IN ('blocks','conditional-blocks','waits-for')")?;
    for index in 0..members.len() {
        let dependent = members[index].receipt.clone();
        let mut sources = HashSet::new();
        for (id, _) in &members[index].tickets {
            for row in edges.query_map([id.as_str()], |r| r.get::<_, String>(0))? {
                let dependency: TicketId = parse("dependency", &row?)?;
                if let Some(&source) = by_ticket.get(&dependency)
                    && source != index
                {
                    sources.insert(source);
                }
            }
        }
        for source in sources {
            members[source].dependents.push(dependent.clone());
        }
    }
    Ok(members)
}
