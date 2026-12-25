//! A host's overdue native sweep that a cloud session runs while no fleet machine of its
//! platform is active.
//!
//! Upkeep files a rescue ticket for the sweep (`ignite_hub`'s `upkeep::native_rescue`), and the
//! session working it runs `ignite audit --nightly <ticket>` as for a nightly matrix. The ticket
//! names the sweep in its metadata instead of in a night's allocation, so the rescue runs in the
//! daytime as well, and its report counts as the host's coverage.

use ignite_core::config::Os;
use ignite_core::explore::{Assignment, Lane};
use ignite_core::ids::{Commit, TicketId};
use ignite_core::time::Timestamp;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use super::invalid;
use super::nightly::{Claim, abandon, capacity};
use crate::Result;
use crate::hub::{fleet_settings, tickets, tip_coverage::native as native_coverage};

/// The metadata key of a rescue ticket, holding a [`Rescue`].
pub const RESCUE_KEY: &str = "native_rescue";

/// How long one claim leases the sweep. A cloud command is stopped after 2 hours, and the
/// session asks again after it, which ends the old lease (see [`abandon`]).
pub const LEASE_S: f64 = 2. * 3600.;

/// The sweep a rescue ticket runs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rescue {
    pub family: String,
    pub platform: Os,
    /// The sweep's deadline, in milliseconds, when the ticket was filed. Upkeep files one
    /// rescue for each deadline the sweep misses.
    pub due: i64,
    /// The CPU seconds one claim may spend: the lease times the container's cores.
    pub cpu_s: u32,
}

/// The rescue that `ticket`'s metadata names, if any.
pub fn of(conn: &Connection, ticket: &TicketId) -> Result<Option<Rescue>> {
    let Some(ticket) = tickets::load(conn, ticket.as_str())? else {
        return Ok(None);
    };
    ticket
        .metadata
        .get(RESCUE_KEY)
        .map(|value| serde_json::from_value(value.clone()).map_err(|e| invalid(&e)))
        .transpose()
}

/// Leases the rescued sweep to the cloud session `machine` on the latest verified master. It
/// declines while a fleet machine of the platform is active again, since that host runs the
/// sweep itself, and finishes once the sweep is no longer overdue.
pub(super) fn claim(
    conn: &Connection,
    machine: &str,
    ticket: &TicketId,
    rescue: &Rescue,
    now: Timestamp,
) -> Result<Claim> {
    let declined = |why: String| Ok(Claim::Declined(why));
    let Rescue {
        family, platform, ..
    } = rescue;
    if !machine.starts_with(ignite_core::config::CLOUD_MACHINE_PREFIX) {
        return declined(format!(
            "only a cloud session runs the rescued {family} sweep"
        ));
    }
    if !capacity(conn)? {
        return declined("the cloud pool is off".into());
    }
    if fleet_settings::platform_active(conn, *platform, now)? {
        abandon(conn, ticket, now)?;
        return declined(format!(
            "a fleet {platform} machine is active again and runs the {family} sweep itself"
        ));
    }
    abandon(conn, ticket, now)?;
    let Some(row) = native_coverage::active(conn)?.into_iter().find(|r| {
        !r.schedule.cloud && r.schedule.family == *family && r.schedule.platform == *platform
    }) else {
        return declined(format!(
            "the policy no longer schedules {family} on {platform}"
        ));
    };
    if !row.repair(now) {
        return Ok(Claim::Finished);
    }
    let master: Option<String> = conn
        .query_row(
            "SELECT prefix_sha FROM promoted_commits ORDER BY promoted_at DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .optional()?;
    let Some(master) = master else {
        return declined("no master has been verified yet".into());
    };
    let master: Commit = master.parse().map_err(|e| invalid(&e))?;
    let expires = now.plus_seconds(LEASE_S);
    let Some(job) = native_coverage::claim_rescue(conn, family, *platform, &master, expires, now)?
    else {
        return declined(format!(
            "the {family} sweep's last run ended without a result ({}); it may run again after {}",
            row.failure.as_deref().unwrap_or("no reason recorded"),
            row.next_try
        ));
    };
    let commit = job.target.clone().unwrap_or(master);
    let packed = serde_json::to_string(&job).map_err(|e| invalid(&e))?;
    conn.execute(
        "INSERT INTO audit_runs(machine,assigned_at,commit_sha,lane,family,ticket,matrix_job)
      VALUES (?1,?2,?3,?4,?5,?6,?7)",
        params![
            machine,
            now.to_string(),
            commit.as_str(),
            Lane::Matrix as u8,
            family,
            ticket.as_str(),
            packed
        ],
    )?;
    Ok(Claim::Assigned(Box::new(Assignment {
        id: conn.last_insert_rowid(),
        commit,
        lane: Lane::Matrix,
        family: family.clone(),
        omitted: None,
        ticket: Some(ticket.clone()),
        max_cpu_s: Some(rescue.cpu_s),
        expires: Some(expires),
        matrix: Some(job),
    })))
}
