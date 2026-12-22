//! Offers a host's overdue Linux sweep to the cloud while no fleet Linux machine is active.
//!
//! The fleet's one Linux machine is off about half the time. While it is off, the families
//! scheduled on it get no verdict on `master`, and a release train could be promoted only with an
//! operator's waiver. A cloud container runs Linux, so upkeep files a ticket that a cloud session
//! takes: it runs `ignite audit --nightly <ticket>`, which leases the overdue sweep
//! (`ignite_store::hub::audits::rescue`) and reports its result as the host's coverage. The same
//! checks run on the same platform, only on another machine.
//!
//! A family qualifies when [`CloudPool::sweeps`] says a container runs it: `[pool.cloud] skips`
//! does not name it, and `[pool.cloud] offers` names every resource its checks hold. One ticket
//! runs one family, so a container never holds the build outputs of two large families at once.

use rusqlite::{Connection, OptionalExtension, params};

use ignite_core::config::{CloudPool, Os};
use ignite_core::protocol::tickets::{BatchRequest, Operation, Status, TicketFields, TicketType};
use ignite_core::time::Timestamp;
use ignite_core::tipround::format_age;
use ignite_core::tipround::native::Coverage;
use ignite_store::Result;
use ignite_store::hub::audits::nightly::cloud_available;
use ignite_store::hub::audits::rescue::{LEASE_S, RESCUE_KEY, Rescue};
use ignite_store::hub::batch::{self, BatchOutcome};
use ignite_store::hub::fleet_settings::platform_active;

use super::filing::UPKEEP;
use crate::routes::dispatch::{Routing, finding_route};

/// The only platform a container runs.
pub(super) const CLOUD_OS: Os = Os::Linux;

/// Files a rescue ticket for `row` when the cloud can take its overdue sweep, and returns the
/// open rescue ticket of the sweep's current deadline, if there is one. Once a deadline's rescue
/// closes, upkeep files another for that deadline only after the host has taken the sweep back:
/// its latest turn began after the close. Otherwise a rescue whose cloud run ended without a
/// pass would be filed again and again for the same deadline. On 2026-12-18 the rescue of
/// `client-corpus` closed because cygnus was active again, cygnus ran the sweep for 31 minutes
/// and was switched off, and no rescue was offered until a justiciar reopened the old one.
pub(super) fn offer(
    conn: &mut Connection,
    row: &Coverage,
    now: Timestamp,
) -> Result<Option<String>> {
    let Some(cloud) = cloud_for(conn, row, now)? else {
        return Ok(None);
    };
    let family = &row.schedule.family;
    let due = row.due.millis();
    let previous = filed(conn, family, due)?;
    if let Some(previous) = &previous {
        let Some(closed) = previous.closed else {
            return Ok(Some(previous.id.clone()));
        };
        if row.claimed.is_none_or(|claimed| claimed <= closed) {
            return Ok(None);
        }
    }
    let rescue = Rescue {
        family: family.clone(),
        platform: CLOUD_OS,
        due,
        cpu_s: (LEASE_S * f64::from(cloud.cores)) as u32,
    };
    let age = format_age(row.overdue(now));
    let fields = TicketFields {
        title: Some(format!("Run the overdue {family} sweep on linux in the cloud")),
        body: Some(format!(
            "No fleet linux machine is active, and the scheduled checks of `{family}` on linux are {age} overdue. Run `ignite audit --nightly <ticket>` with this ticket's own ID in its leased tree. It leases the overdue sweep on the latest verified master, runs every check of the family and reports the result as the host's coverage. If it stops and says to continue, run the same command again until it finishes. If it says a fleet linux machine is active again, close the ticket with that reason. Keep the tree clean, make no code changes and close the ticket with the result: the checks that passed and any that failed."
        )),
        acceptance: Some(
            "The sweep reported a result for the latest verified master, or a fleet linux machine took it back.".into(),
        ),
        metadata: Some([(RESCUE_KEY.to_owned(), serde_json::json!(rescue))].into()),
        labels: Some(vec![
            "machine:cloud".to_owned(),
            "tier:light".to_owned(),
            "audit".to_owned(),
        ]),
        ticket_type: Some(TicketType::Task),
        status: Some(Status::Open),
        priority: Some(1),
        allocation: Some(Some(1000)),
        ..TicketFields::default()
    };
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops: vec![Operation::Create {
            fields,
            parent: None,
            deps: Vec::new(),
            request_key: Some(match &previous {
                Some(previous) => {
                    format!(
                        "native-rescue-{CLOUD_OS}-{family}-{due}-after-{}",
                        previous.id
                    )
                }
                None => format!("native-rescue-{CLOUD_OS}-{family}-{due}"),
            }),
        }],
    };
    Ok(
        match batch::apply(conn, &request, UPKEEP.actor, UPKEEP.machine, now)? {
            BatchOutcome::Applied(reply) => Some(reply.results[0].id.to_string()),
            BatchOutcome::Conflict(_) => None,
        },
    )
}

/// Closes each unclaimed rescue ticket whose sweep the cloud should no longer take: it passed,
/// its schedule changed, or a fleet Linux machine is active again. A claimed one is left to its
/// session, whose next claim says why it is finished or declined.
pub(super) fn withdraw(conn: &mut Connection, rows: &[Coverage], now: Timestamp) -> Result<()> {
    let open: Vec<(String, String)> = conn
        .prepare(
            "SELECT id, json_extract(metadata, '$.native_rescue') FROM tickets
             WHERE status = 'open' AND json_extract(metadata, '$.native_rescue') IS NOT NULL",
        )?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    for (id, rescue) in open {
        let Ok(rescue) = serde_json::from_str::<Rescue>(&rescue) else {
            continue;
        };
        let wanted = match rows.iter().find(|row| {
            !row.schedule.cloud
                && row.schedule.family == rescue.family
                && row.schedule.platform == rescue.platform
        }) {
            Some(row) => cloud_for(conn, row, now)?.is_some(),
            None => false,
        };
        if wanted {
            continue;
        }
        let reason = format!(
            "The cloud no longer needs to run the {} sweep on {}: it is no longer overdue, its schedule changed, or a fleet {} machine is active again.",
            rescue.family, rescue.platform, rescue.platform
        );
        batch::apply_automatic(
            conn,
            &BatchRequest {
                preconditions: Vec::new(),
                ops: vec![Operation::Close {
                    id,
                    reason,
                    include_ready: false,
                }],
            },
            UPKEEP.actor,
            "",
            now,
        )?;
    }
    Ok(())
}

/// The cloud pool, when it can take `row`'s sweep now: the sweep is a host's Linux sweep that is
/// overdue enough to need repair, no fleet Linux machine is active, the cloud can accept work,
/// and a container runs the family.
fn cloud_for(conn: &Connection, row: &Coverage, now: Timestamp) -> Result<Option<CloudPool>> {
    if row.schedule.cloud
        || row.schedule.platform != CLOUD_OS
        || !row.repair(now)
        || platform_active(conn, CLOUD_OS, now)?
        || !cloud_available(conn, now)?
    {
        return Ok(None);
    }
    let Some(cloud) = Routing::load(conn)?.cloud else {
        return Ok(None);
    };
    let Some(route) = finding_route(conn, &row.schedule.family)? else {
        return Ok(None);
    };
    Ok(cloud
        .sweeps(&row.schedule.family, &route.platforms, &route.resources)
        .then_some(cloud))
}

/// A rescue ticket already filed for a deadline.
struct Filed {
    id: String,
    /// When it closed, or `None` while it is open.
    closed: Option<Timestamp>,
}

/// The newest rescue ticket filed for `family`'s deadline `due`.
fn filed(conn: &Connection, family: &str, due: i64) -> Result<Option<Filed>> {
    let row: Option<(String, String, Option<String>)> = conn
        .query_row(
            "SELECT id, status, closed_at FROM tickets
             WHERE json_extract(metadata, '$.native_rescue.family') = ?1
               AND json_extract(metadata, '$.native_rescue.platform') = ?2
               AND json_extract(metadata, '$.native_rescue.due') = ?3
             ORDER BY created_at DESC LIMIT 1",
            params![family, CLOUD_OS.as_str(), due],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    Ok(row.map(|(id, status, closed_at)| Filed {
        id,
        // A closed ticket without a parseable close time counts as closed long ago, so the
        // host's next turn lets upkeep offer the sweep again.
        closed: (status == "closed").then(|| {
            closed_at
                .and_then(|at| at.parse().ok())
                .unwrap_or(Timestamp::from_millis(0))
        }),
    }))
}
