//! Only the outstanding platform-specific failures constrain dispatch. Verification still
//! needs the platform of each check, even when the group can go to more than one OS.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, params};
use serde_json::{Value, json};

use ignite_core::config::Os;
use ignite_core::ids::TicketId;
use ignite_core::protocol::hub::RegressionReport;
use ignite_core::protocol::tickets::{Operation, Status, Ticket, TicketFields};
use ignite_store::Result;
use ignite_store::hub::{fleet, fleet_settings, pins, tickets, tips};

use super::CULPRIT_CHECK_KEY;
use crate::routes::dispatch::finding_routes;
use crate::upkeep::culprit_affinity;

/// The labels that providers are reserved for and that `culprit` has or inherits. Its repair
/// gets them, so that those providers can take it too.
pub(super) fn reservation_labels(
    conn: &Connection,
    culprit: Option<&TicketId>,
) -> Result<Vec<String>> {
    let reservations = fleet_settings::settings(conn)?.reservations;
    let (Some(culprit), Some(reservations)) = (culprit, reservations) else {
        return Ok(Vec::new());
    };
    let labels = pins::lineage_labels(conn, culprit.as_str())?;
    let shared: BTreeSet<String> = reservations
        .into_values()
        .filter(|label| labels.contains(label))
        .collect();
    Ok(shared.into_iter().collect())
}

/// The last requirement Ignite chose. A different requirement is an explicit host override.
pub(super) const AUTO_OS: &str = "ignite_regression_os";

/// Before Ignite recorded its choice, only creating a ticket with Ignite's `label` set its OS
/// automatically. An existing requirement on a ticket that received a moved check belongs to
/// that ticket.
pub(super) fn explicit_os(conn: &Connection, ticket: &Ticket, label: &str) -> Result<bool> {
    if ticket.needs_os.is_none() {
        return Ok(false);
    }
    if let Some(automatic) = ticket.metadata.get(AUTO_OS) {
        return Ok(*automatic != json!(ticket.needs_os));
    }
    let history = tickets::history(conn, ticket.id.as_str())?;
    let Some((first, later)) = history.split_first() else {
        return Ok(true);
    };
    let regression = first
        .change
        .get("labels")
        .and_then(|labels| labels.get(1))
        .and_then(Value::as_array)
        .is_some_and(|labels| labels.iter().any(|named| named == label));
    Ok(!regression || later.iter().any(|row| row.change.get("needs_os").is_some()))
}

/// Dispatch checks every worker against the failing families and the families it skips.
/// A separate OS requirement is needed only for a single-system family. Without a
/// published declaration, keep the reporting system as the conservative default.
pub(super) fn repair_os(conn: &Connection, report: &RegressionReport) -> Result<Option<Os>> {
    required_os(conn, None, Some(report))
}

/// Older rows used their ticket's OS for proof. Save it before changing the requirement
/// or moving the check. An empty string already identifies a platform-independent result.
fn preserve_platform(conn: &Connection, ticket: &Ticket) -> Result<()> {
    if let Some(os) = ticket.needs_os {
        conn.execute(
            "UPDATE regressions SET platform = ?2 WHERE ticket = ?1 AND platform IS NULL
             AND state IN (?3, ?4)",
            params![ticket.id.as_str(), os.as_str(), tips::OPEN, tips::REOPENED],
        )?;
    }
    Ok(())
}

/// Include an incoming report in place of the previous failure of the same check.
pub(super) fn needed_os(
    conn: &Connection,
    ticket: &Ticket,
    report: Option<&RegressionReport>,
) -> Result<Option<Os>> {
    if explicit_os(conn, ticket, "regression")? {
        return Ok(ticket.needs_os);
    }
    let needed = required_os(conn, Some(ticket), report)?;
    if needed != ticket.needs_os {
        preserve_platform(conn, ticket)?;
    }
    Ok(needed)
}

fn required_os(
    conn: &Connection,
    ticket: Option<&Ticket>,
    report: Option<&RegressionReport>,
) -> Result<Option<Os>> {
    let routes = finding_routes(conn)?;
    let requirement = |family: &str, failed| {
        routes
            .get(family)
            .map_or(failed, |route| route.platforms.only())
    };
    let mut needed = report.and_then(|r| requirement(r.check.family(), r.platform));
    let Some(ticket) = ticket else {
        return Ok(needed);
    };
    let mut stmt = conn.prepare(
        "SELECT check_name, platform FROM regressions
         WHERE ticket = ?1 AND state IN (?2, ?3) AND check_name IS NOT ?4",
    )?;
    let rows = stmt.query_map(
        params![
            ticket.id.as_str(),
            tips::OPEN,
            tips::REOPENED,
            report.map(|r| r.check.as_str())
        ],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?)),
    )?;
    for row in rows {
        let (name, platform) = row?;
        let failed = platform.as_deref().map_or(ticket.needs_os, |value| {
            [Os::Macos, Os::Windows, Os::Linux]
                .into_iter()
                .find(|os| os.as_str() == value)
        });
        let family = name.split_once(':').map_or("", |(family, _)| family);
        let Some(os) = requirement(family, failed) else {
            continue;
        };
        if needed.is_some_and(|other| other != os) {
            // A mixed group has no single OS requirement.
            return Ok(None);
        }
        needed = Some(os);
    }
    Ok(needed)
}

/// Reconsider a ticket after a move or a change to the published declarations.
pub(super) fn refresh(conn: &Connection, ticket: &Ticket) -> Result<Option<Operation>> {
    let needed = needed_os(conn, ticket, None)?;
    if ticket.needs_os == needed {
        return Ok(None);
    }
    let mut set_meta = BTreeMap::from([(AUTO_OS.to_owned(), json!(needed))]);
    let (add_labels, remove_labels, unset_meta) = if let Some(pin) =
        culprit_affinity::affinity(ticket)
        && !culprit_affinity::fits_os(conn, &pin, needed)?
    {
        culprit_affinity::update(ticket, None, &mut set_meta)
    } else {
        (Vec::new(), Vec::new(), Vec::new())
    };
    if ticket.status == Status::Open {
        fleet::release_reservation(conn, ticket.id.as_str())?;
    }
    Ok(Some(Operation::Update {
        id: ticket.id.to_string(),
        set: Some(TicketFields {
            needs_os: Some(needed),
            ..TicketFields::default()
        }),
        add_labels,
        remove_labels,
        set_meta,
        unset_meta,
    }))
}

/// When the old culprit's check is already fixed or has moved, its transcript must not
/// prevent a later search for the newly failing check from selecting an eligible worker.
pub(super) fn stale_culprit(
    conn: &Connection,
    ticket: &Ticket,
    report: &RegressionReport,
) -> Result<bool> {
    let Some(check) = ticket
        .metadata
        .get(CULPRIT_CHECK_KEY)
        .and_then(Value::as_str)
    else {
        return Ok(false);
    };
    if check == report.check.as_str() {
        return Ok(false);
    }
    conn.query_row(
        "SELECT NOT EXISTS(SELECT 1 FROM regressions WHERE ticket = ?1 AND check_name = ?2
         AND state IN (?3, ?4))",
        params![ticket.id.as_str(), check, tips::OPEN, tips::REOPENED],
        |row| row.get(0),
    )
    .map_err(Into::into)
}
