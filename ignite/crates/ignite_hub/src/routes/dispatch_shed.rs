//! The build tickets a machine holds and its limit, counted as `POST /next` counts them, for
//! the reply to each heartbeat that carries a machine sample (see
//! `ignite_core::protocol::hub::shed`).

use rusqlite::Connection;

use ignite_core::dispatch_pressure::{Budget, DispatchPressure};
use ignite_core::ids::TicketId;
use ignite_core::protocol::emergency::Emergency;
use ignite_core::protocol::hub::shed::{BuildHoldings, HeldBuild};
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

/// The newest claimed build ticket on a machine that cannot land under the current freeze or
/// hold, and the total number of build tickets the machine holds.
pub struct StallShedCandidate {
    pub held_count: u32,
    pub victim: TicketId,
}

/// Finds the newest claimed build ticket on `machine` that cannot land under the current freeze
/// or hold, using the same build-ticket count and ordering as [`holdings`].
pub fn stall_shed_candidate(
    conn: &Connection,
    machine: &str,
    now: Timestamp,
) -> Result<Option<StallShedCandidate>> {
    let requirements = Requirements::load(conn)?;
    let capacity = capacity::read(
        conn,
        machine,
        &history(conn, machine)?,
        &landed_files(conn)?,
        now,
        &requirements,
        Budget::new(None, None, now),
    )?;
    let held_count = u32::try_from(capacity.builds.len()).unwrap_or(u32::MAX);
    let active_emergency = emergency::in_force(conn, now)?;
    let mut builds = capacity.builds;
    builds.sort_by_key(|(_, since, _)| std::cmp::Reverse(*since));
    for (id, _, claimed) in builds {
        if !claimed {
            continue;
        }
        let Some(ticket) = tickets::load(conn, &id)? else {
            continue;
        };
        if ticket.session.is_none() {
            continue;
        }
        if protected_from_stall_shed(conn, &id, active_emergency.as_ref(), now)? {
            continue;
        }
        return Ok(Some(StallShedCandidate {
            held_count,
            victim: ticket.id,
        }));
    }
    Ok(None)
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
        let session = if claimed {
            tickets::load(conn, &id)?.and_then(|ticket| ticket.session)
        } else {
            None
        };
        held_builds.push(HeldBuild {
            limit: fleet::handoff_limit(conn, machine, &id)?,
            master_blocker: protected_from_stall_shed(conn, &id, active_emergency.as_ref(), now)?,
            ticket: TicketId::new(&id).map_err(|e| StoreError::Invalid(e.to_string()))?,
            session,
            since,
        });
    }
    held_builds.sort_by_key(|held| std::cmp::Reverse(held.since));
    Ok(Some(BuildHoldings {
        limit,
        tickets: held_builds,
    }))
}
