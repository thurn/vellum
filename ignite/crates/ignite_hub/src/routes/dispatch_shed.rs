//! The build tickets a machine holds and its limit, counted as `POST /next` counts them, for
//! the reply to each heartbeat that carries a machine sample (see
//! `ignite_core::protocol::hub::shed`).

use std::collections::HashSet;

use rusqlite::Connection;

use ignite_core::dispatch_pressure::{Budget, DispatchPressure};
use ignite_core::ids::TicketId;
use ignite_core::protocol::emergency::Emergency;
use ignite_core::protocol::hub::shed::{BuildHoldings, HeldBuild, is_seasoned_p1};
use ignite_core::shares::priority_band;
use ignite_core::time::Timestamp;
use ignite_store::hub::{emergency, fleet, tickets};
use ignite_store::{Result, StoreError};

use super::{Requirements, capacity, held, history, landed_files};

/// Whether `id` is protected from stall shedding: it holds `master` back, is an incident or
/// top-epic P0 ticket while `master` is held back, or is allowed to land under the active
/// emergency.
fn protected_from_stall_shed(
    conn: &Connection,
    id: &str,
    active_emergency: Option<&Emergency>,
    now: Timestamp,
) -> Result<bool> {
    if held::holds_master_id(conn, id)? {
        return Ok(true);
    }
    let Some(ticket) = tickets::load(conn, id)? else {
        return Ok(false);
    };
    if held::is_stall_priority(conn, &ticket, now)? {
        return Ok(true);
    }
    Ok(active_emergency.is_some_and(|e| e.allows(&ticket.id, "land")))
}

/// The claimed build tickets a machine may give back for a waiting stall-priority ticket, and
/// the total number of build tickets the machine holds.
pub struct StallShedCandidates {
    pub held_count: u32,
    /// Newest claim first, and never empty.
    pub victims: Vec<TicketId>,
}

/// The tickets whose worker on `machine` was landing, releasing or closing them at the machine's
/// last heartbeat. The daemon checks again when it sheds.
fn ending(conn: &Connection, machine: &str) -> Result<HashSet<String>> {
    Ok(fleet::workers(conn, machine)?
        .into_iter()
        .filter(|worker| {
            worker.command_running
                && worker
                    .command
                    .as_deref()
                    .and_then(|command| command.split_whitespace().next())
                    .is_some_and(|verb| matches!(verb, "land" | "release" | "close"))
        })
        .filter_map(|worker| worker.ticket)
        .collect())
}

/// Finds the claimed build tickets on `machine` that cannot land under the current freeze or
/// hold, using the same build-ticket count and ordering as [`holdings`]. It leaves out a ticket
/// that is landing and one a person's session holds, because the daemon takes back neither, with
/// `keep_p0` every P0 ticket, and with `spare_seasoned_p1` a P1 ticket worked for an hour.
pub fn stall_shed_candidates(
    conn: &Connection,
    machine: &str,
    keep_p0: bool,
    spare_seasoned_p1: bool,
    now: Timestamp,
) -> Result<Option<StallShedCandidates>> {
    let requirements = Requirements::load(conn)?;
    let report = ignite_store::hub::capacity::for_machine(conn, machine, now)?.map(|(_, r)| r);
    let pressure = report.as_ref().map(|report| DispatchPressure {
        slot_holders: report.slot_holders.clone(),
        ..DispatchPressure::default()
    });
    let admit_cores = report
        .as_ref()
        .map(|report| report.admit_cores)
        .filter(|cores| *cores > 0.0);
    let capacity = capacity::read(
        conn,
        machine,
        &history(conn, machine)?,
        &landed_files(conn)?,
        now,
        &requirements,
        Budget::new(pressure.as_ref(), admit_cores, now),
    )?;
    let held_count = u32::try_from(capacity.builds.len()).unwrap_or(u32::MAX);
    let active_emergency = emergency::in_force(conn, now)?;
    let mut builds = capacity.builds;
    builds.sort_by_key(|(_, since, _)| std::cmp::Reverse(*since));
    let ending = ending(conn, machine)?;
    let mut victims = Vec::new();
    for (id, since, claimed) in builds {
        if !claimed {
            continue;
        }
        let Some(ticket) = tickets::load(conn, &id)? else {
            continue;
        };
        if ticket
            .session
            .as_ref()
            .is_none_or(|session| !session.is_cli())
            || ending.contains(&id)
            || (keep_p0 && priority_band(ticket.local_allocation()) == 0)
            || (spare_seasoned_p1
                && is_seasoned_p1(Some(priority_band(ticket.local_allocation())), since, now))
        {
            continue;
        }
        if protected_from_stall_shed(conn, &id, active_emergency.as_ref(), now)? {
            continue;
        }
        victims.push(ticket.id);
    }
    Ok((!victims.is_empty()).then_some(StallShedCandidates {
        held_count,
        victims,
    }))
}

/// The machine's build tickets, newest claim first, and its limit; `None` when it reported no
/// cores to set a limit by.
pub fn holdings(
    conn: &Connection,
    machine: &str,
    pressure: &DispatchPressure,
    admit_cores: f64,
    now: Timestamp,
) -> Result<Option<BuildHoldings>> {
    let requirements = Requirements::load(conn)?;
    let capacity = capacity::read(
        conn,
        machine,
        &history(conn, machine)?,
        &landed_files(conn)?,
        now,
        &requirements,
        Budget::new(Some(pressure), Some(admit_cores), now),
    )?;
    let Some(limit) = capacity.budget.build_limit() else {
        return Ok(None);
    };
    let active_emergency = emergency::in_force(conn, now)?;
    let mut held_builds = Vec::with_capacity(capacity.builds.len());
    for (id, since, claimed) in capacity.builds {
        let ticket = if claimed {
            tickets::load(conn, &id)?
        } else {
            None
        };
        let priority = ticket
            .as_ref()
            .map(|ticket| priority_band(ticket.local_allocation()));
        let session = ticket.and_then(|ticket| ticket.session);
        held_builds.push(HeldBuild {
            limit: fleet::handoff_limit(conn, machine, &id)?,
            master_blocker: protected_from_stall_shed(conn, &id, active_emergency.as_ref(), now)?,
            ticket: TicketId::new(&id).map_err(|e| StoreError::Invalid(e.to_string()))?,
            session,
            since,
            priority,
        });
    }
    held_builds.sort_by_key(|held| std::cmp::Reverse(held.since));
    Ok(Some(BuildHoldings {
        limit,
        tickets: held_builds,
    }))
}
