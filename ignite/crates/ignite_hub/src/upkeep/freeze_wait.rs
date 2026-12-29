//! Leave freeze recovery with upkeep only while the selected tip can advance by itself.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use ignite_core::config::Os;
use ignite_core::ids::{Commit, Handle, TicketId};
use ignite_core::protocol::emergency::EmergencyScope;
use ignite_core::protocol::hub::{Landed, ResultKey, TipFailure};
use ignite_core::time::Timestamp;
use ignite_core::tipround::TIP_STALL_SECONDS;
use ignite_store::hub::{emergency, fleet, fleet_settings, tip_rounds, tips};
use ignite_store::{Result, StoreError};

use super::{Freeze, STATE_KEY, belongs_to, caught_up};
use crate::upkeep::{
    parse_time, platform_wait::WAIT_SCOPE_KEY, regression_stalls, regressions,
    stuck::TIP_WAIT_SECONDS,
};

pub(super) fn state(conn: &Connection) -> Result<Option<Freeze>> {
    let value: Option<String> = conn
        .query_row(
            "SELECT value FROM meta WHERE key = ?1",
            [STATE_KEY],
            |row| row.get(0),
        )
        .optional()?;
    value
        .map(|json| {
            serde_json::from_str(&json)
                .map_err(|error| StoreError::Invalid(format!("the stored freeze: {error}")))
        })
        .transpose()
}

pub(super) fn set_state(conn: &Connection, freeze: Option<&Freeze>) -> Result<()> {
    match freeze {
        Some(freeze) => {
            let json = serde_json::to_string(freeze)
                .map_err(|error| StoreError::Invalid(format!("freeze: {error}")))?;
            conn.execute(
                "INSERT INTO meta (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![STATE_KEY, json],
            )?;
        }
        None => {
            conn.execute("DELETE FROM meta WHERE key = ?1", [STATE_KEY])?;
        }
    }
    Ok(())
}

/// Whether a tip has waited [`TIP_WAIT_SECONDS`] for verification while a full-time machine
/// that is not switched off has not reported since the tip arrived: the case
/// [`super::super::silent`] files a ticket for. Freezing landings would not bring that machine back.
pub(super) fn waiting_on_silent_machine(conn: &Connection, now: Timestamp) -> Result<bool> {
    let cutoff = now.plus_seconds(-TIP_WAIT_SECONDS).to_string();
    let oldest: Option<String> = conn
        .query_row(
            "SELECT seen FROM tips WHERE state IN ('seen', 'verifying') AND seen <= ?1
             ORDER BY seen LIMIT 1",
            [cutoff],
            |row| row.get(0),
        )
        .optional()?;
    let Some(seen) = oldest else {
        return Ok(false);
    };
    let seen = parse_time(&seen)?;
    let settings = fleet_settings::settings(conn)?;
    for machine in fleet::machines(conn)? {
        let setting = settings.machine(&machine.name);
        if setting.state == ignite_core::fleet::MachineState::Off || setting.part_time {
            continue;
        }
        if parse_time(&machine.last_seen)? < seen {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Heartbeats normally arrive every ten seconds. A silent daemon cannot vouch for a live round.
const ROUND_REPORT_SECONDS: f64 = 120.0;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Verification {
    /// Platforms already unavailable when the owner checked. Losing another platform can
    /// leave required results missing even if a round on the remaining platform advances.
    unavailable: BTreeSet<Os>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    repair: Option<RepairWait>,
    /// The earlier landing a fallback round was checking when the owner parked. Only that
    /// round keeps recovery parked: a fallback that starts later wakes it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fallback: Option<Commit>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct RepairWait {
    evidence: RepairEvidence,
    until: Timestamp,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct RepairEvidence {
    commit: Commit,
    failures: Vec<ResultKey>,
}

enum Progress {
    Verifying,
    Repairing(RepairEvidence),
    /// A round is checking this earlier landing to move `master` while the failed tip after it
    /// waits on repairs.
    Fallback(Commit),
}

/// A recovery worker can reproduce and fix a failure before the verifier files its
/// regression. Keep the exact key at landing because another run can replace the cached
/// result. This only lets a worker request a bounded wait. Verification still has to pass.
pub(crate) fn note_reproduction(conn: &Connection, landed: &Landed) -> Result<()> {
    let Some(mut freeze) = state(conn)?.filter(|f| f.ticket == landed.ticket) else {
        return Ok(());
    };
    freeze.reproduced = None;
    if let Some(report) = tips::candidate_failures(conn)?
        && let [key] = report.checks.as_slice()
        && !landed.still_failing.contains(&key.check)
        && conn.query_row(
            "SELECT EXISTS (
                SELECT 1 FROM results p JOIN records r ON r.id = p.record
                JOIN tickets t ON t.id = r.ticket
                WHERE p.check_name = ?1 AND p.hash = ?2 AND p.platform = ?3
                  AND p.outcome = 'fail' AND r.ticket = ?4 AND r.session = ?5
                  AND r.verb = 'test' AND r.commit_sha = ?6 AND r.at >= t.claimed_at
            )",
            params![
                key.check.as_str(),
                key.hash.as_str(),
                key.platform.map_or_default(Os::as_str),
                landed.ticket.as_str(),
                landed.session.as_str(),
                report.commit.as_str(),
            ],
            |row| row.get::<_, bool>(0),
        )?
    {
        freeze.reproduced = Some(report);
    }
    set_state(conn, Some(&freeze))
}

/// Updates the freeze along with its owner's release. Ordinary releases clear the wait so
/// their next worker can act immediately.
pub(crate) fn release_recovery(
    conn: &Connection,
    ticket: &TicketId,
    park: bool,
    now: Timestamp,
) -> Result<()> {
    let Some(mut freeze) = state(conn)?.filter(|freeze| &freeze.ticket == ticket) else {
        return if park {
            Err(StoreError::Rejected(
                "only the landings freeze's recovery ticket can await tip verification".to_owned(),
            ))
        } else {
            Ok(())
        };
    };
    if !park && freeze.waiting.is_none() {
        return Ok(());
    }
    freeze.waiting = if park {
        if !emergency::in_force(conn, now)?.is_some_and(|current| {
            current.scope == EmergencyScope::Landings && belongs_to(&current, &freeze)
        }) {
            return Err(StoreError::Rejected(
                "the landings freeze has ended".to_owned(),
            ));
        }
        let unavailable = unavailable(conn, now)?;
        let mut fallback = None;
        let repair = if caught_up(conn, freeze.since, now)? {
            None
        } else {
            match progress(conn, now, &freeze)? {
                Some(Progress::Verifying) => None,
                Some(Progress::Fallback(commit)) => {
                    fallback = Some(commit);
                    None
                }
                Some(Progress::Repairing(evidence)) => Some(RepairWait {
                    evidence,
                    until: now.plus_seconds(TIP_STALL_SECONDS as f64),
                }),
                None => {
                    return Err(StoreError::Rejected(
                        "the selected tip has neither progressing verification nor an owned repair for every required failure".to_owned(),
                    ));
                }
            }
        };
        Some(Verification {
            unavailable,
            repair,
            fallback,
        })
    } else {
        None
    };
    set_state(conn, Some(&freeze))
}

/// The recovery ticket dispatch leaves to upkeep. Read live evidence on every offer so a
/// lost round, new failure or newly missing platform takes effect without waiting for a
/// periodic upkeep pass. On promotion, leave the ticket to the usual freeze closing path.
pub(crate) fn parked_recovery(conn: &Connection, now: Timestamp) -> Result<Option<TicketId>> {
    let Some(freeze) = state(conn)? else {
        return Ok(None);
    };
    let Some(waiting) = &freeze.waiting else {
        return Ok(None);
    };
    if caught_up(conn, freeze.since, now)? {
        return Ok(Some(freeze.ticket));
    }
    if !emergency::in_force(conn, now)?.is_some_and(|current| {
        current.scope == EmergencyScope::Landings && belongs_to(&current, &freeze)
    }) || !unavailable(conn, now)?.is_subset(&waiting.unavailable)
    {
        return Ok(None);
    }
    let parked = match progress(conn, now, &freeze)? {
        Some(Progress::Verifying) => true,
        Some(Progress::Fallback(commit)) => waiting.fallback.as_ref() == Some(&commit),
        Some(Progress::Repairing(evidence)) => waiting
            .repair
            .as_ref()
            .is_some_and(|repair| now < repair.until && repair.evidence == evidence),
        None => false,
    };
    Ok(parked.then_some(freeze.ticket))
}

fn unavailable(conn: &Connection, now: Timestamp) -> Result<BTreeSet<Os>> {
    let settings = fleet_settings::settings(conn)?;
    let mut platforms = fleet_settings::unavailable_platforms(conn, &settings, now)?;
    platforms.extend(fleet_settings::checks_only_platforms(conn, &settings, now)?);
    Ok(platforms)
}

/// Whether an online, active machine is currently reporting non-stalled tip-round activity on
/// `commit`.
pub(crate) fn candidate_has_active_round(
    conn: &Connection,
    commit: &Commit,
    now: Timestamp,
) -> Result<bool> {
    Ok(!candidate_active_rounds(conn, commit, now)?.is_empty())
}

/// The advancing round on each reporting machine. Handles distinguish a replacement round on
/// the same commit from the verification a worker already investigated.
pub(crate) fn candidate_active_rounds(
    conn: &Connection,
    commit: &Commit,
    now: Timestamp,
) -> Result<BTreeMap<String, Handle>> {
    let settings = fleet_settings::settings(conn)?;
    let stuck = fleet_settings::storage_stuck_map(conn)?;
    let cutoff = now.plus_seconds(-ROUND_REPORT_SECONDS).to_string();
    let mut rounds = BTreeMap::new();
    for machine in fleet::machines(conn)? {
        if machine.last_seen <= cutoff
            || !fleet_settings::machine_online_and_active(&machine, &settings, &stuck, now)
        {
            continue;
        }
        if let Some(activity) = tip_rounds::activity(conn, &machine.id)?
            && &activity.commit == commit
            && now.seconds_since(activity.progress_at) < TIP_STALL_SECONDS as f64
        {
            rounds.insert(machine.id, activity.handle);
        }
    }
    Ok(rounds)
}

fn progress(conn: &Connection, now: Timestamp, freeze: &Freeze) -> Result<Option<Progress>> {
    let Some(tip) = tips::candidate(conn)? else {
        return Ok(None);
    };
    if let Some(descendant) = tip.failed_descendant() {
        return fallback_progress(conn, &tip.commit, descendant, now, freeze);
    }
    let Some((failures, seen)) = candidate_failures(conn, &tip.commit)? else {
        return Ok(None);
    };
    let Some(waiting_on_repair) =
        failures_accounted_for(conn, &tip.commit, &failures, seen, now, freeze)?
    else {
        return Ok(None);
    };
    if !open_repairs_progressing(conn, now, &freeze.ticket)? {
        return Ok(None);
    }
    if waiting_on_repair {
        return Ok(Some(Progress::Repairing(RepairEvidence {
            commit: tip.commit,
            failures,
        })));
    }
    Ok(candidate_has_active_round(conn, &tip.commit, now)?.then_some(Progress::Verifying))
}

/// A fallback round checks an earlier landing so that `master` can move while the failed tip
/// after it waits on repairs. It is progress while a machine advances it and every failure of
/// the failed tip has a progressing owner or a landed repair. Before, any fallback woke
/// recovery: on 2026-12-12 between 7:35 and 7:45 PM Pacific the freeze's recovery ticket was
/// offered three times while one fallback round ran and every failure had an owner, because
/// `ignite release --await-tip` refused to park during it.
fn fallback_progress(
    conn: &Connection,
    commit: &Commit,
    descendant: &Commit,
    now: Timestamp,
    freeze: &Freeze,
) -> Result<Option<Progress>> {
    let Some((failures, seen)) = candidate_failures(conn, descendant)? else {
        return Ok(None);
    };
    if failures_accounted_for(conn, descendant, &failures, seen, now, freeze)?.is_none()
        || !open_repairs_progressing(conn, now, &freeze.ticket)?
    {
        return Ok(None);
    }
    Ok(candidate_has_active_round(conn, commit, now)?.then(|| Progress::Fallback(commit.clone())))
}

/// Every open regression ticket must be owned and progressing, except the freeze recovery
/// ticket itself once it has landed a fix: landing under the freeze recovery ticket keeps that
/// ticket open until `master` catches up, and `failures_accounted_for` already wakes it if the
/// selected tip still has a failure from at or after its landing.
fn open_repairs_progressing(
    conn: &Connection,
    now: Timestamp,
    freeze_ticket: &TicketId,
) -> Result<bool> {
    let freeze_landed = ticket_landed_at(conn, freeze_ticket.as_str())?.is_some();
    Ok(regression_stalls::open_repairs(conn, now)?
        .into_iter()
        .filter(|(id, _)| !(freeze_landed && id == freeze_ticket.as_str()))
        .all(|(_, status)| status.owned && status.stall.is_none()))
}

/// A tip's state, failure, observed failures, whether a platform wait names it, and when the
/// hub first saw it.
type CandidateRow = (String, Option<String>, Option<String>, bool, String);

/// The failures recorded at the candidate `commit`, with when the hub first saw it.
fn candidate_failures(
    conn: &Connection,
    commit: &Commit,
) -> Result<Option<(Vec<ResultKey>, Timestamp)>> {
    let row: Option<CandidateRow> = conn
        .query_row(
            "SELECT state, failure, observed_failures,
                    EXISTS (
                      SELECT 1 FROM tickets WHERE status != 'closed'
                        AND json_extract(metadata, '$.' || ?2 || '.commit') = ?1
                    ),
                    seen
             FROM tips WHERE commit_sha = ?1",
            params![commit.as_str(), WAIT_SCOPE_KEY],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .optional()?;
    let Some((state, failure, observed_failures, has_platform_wait, seen)) = row else {
        return Ok(None);
    };
    if has_platform_wait || !matches!(state.as_str(), "seen" | "verifying" | "failed") {
        return Ok(None);
    }
    let failures = recorded_failures(failure.as_deref(), observed_failures.as_deref())?;
    let seen = Timestamp::parse(&seen)
        .map_err(|error| StoreError::Invalid(format!("tip seen time {seen:?}: {error}")))?;
    Ok((state != "failed" || !failures.is_empty()).then_some((failures, seen)))
}

fn recorded_failures(
    failure: Option<&str>,
    observed_failures: Option<&str>,
) -> Result<Vec<ResultKey>> {
    let mut keys = Vec::new();
    if let Some(raw) = failure {
        let parsed: TipFailure = serde_json::from_str(raw)
            .map_err(|error| StoreError::Invalid(format!("tip failure: {error}")))?;
        keys.extend(parsed.checks);
    }
    if let Some(raw) = observed_failures {
        let parsed: Vec<ResultKey> = serde_json::from_str(raw)
            .map_err(|error| StoreError::Invalid(format!("observed tip failures: {error}")))?;
        keys.extend(parsed);
    }
    keys.sort_by(|left, right| {
        (left.check.as_str(), left.hash.as_str(), left.platform).cmp(&(
            right.check.as_str(),
            right.hash.as_str(),
            right.platform,
        ))
    });
    keys.dedup();
    Ok(keys)
}

/// Each required failure needs a progressing regression owner, or a regression ticket that
/// closed with a landing after the candidate was `seen`, or the freeze recovery ticket itself
/// having landed a fix after `seen`: that fix is in a newer tip, which tip verification selects
/// next. Report whether any such check is still enabled, which means the candidate needs a
/// repair before it can verify.
fn failures_accounted_for(
    conn: &Connection,
    commit: &Commit,
    failures: &[ResultKey],
    seen: Timestamp,
    now: Timestamp,
    freeze: &Freeze,
) -> Result<Option<bool>> {
    if failures.is_empty() {
        return Ok(Some(false));
    }
    let freeze_repaired =
        ticket_landed_at(conn, freeze.ticket.as_str())?.is_some_and(|at| at > seen);
    let settings = fleet_settings::settings(conn)?;
    let deferred = fleet_settings::unavailable_platforms(conn, &settings, now)?;
    let mut check_state = conn.prepare_cached("SELECT state FROM checks WHERE name = ?1")?;
    let mut regression_ticket = conn.prepare_cached(
        "SELECT r.ticket FROM regressions r JOIN tickets t ON t.id = r.ticket
         WHERE r.check_name = ?1 AND r.state IN (?2, ?3) AND t.status != 'closed'
           AND (r.platform IS NULL OR r.platform = ?4)",
    )?;
    let mut waiting_on_repair = false;
    let mut repair_tickets = BTreeSet::new();
    for key in failures {
        if key.platform.is_some_and(|os| deferred.contains(&os)) {
            continue;
        }
        let state: Option<String> = check_state
            .query_row([key.check.as_str()], |row| row.get(0))
            .optional()?;
        waiting_on_repair |= state.as_deref() != Some("off");
        let ticket: Option<String> = regression_ticket
            .query_row(
                params![
                    key.check.as_str(),
                    tips::OPEN,
                    tips::REOPENED,
                    key.platform.map_or_default(Os::as_str)
                ],
                |row| row.get(0),
            )
            .optional()?;
        match ticket {
            Some(ticket) if freeze_repaired && ticket == freeze.ticket.as_str() => {}
            Some(ticket) => {
                repair_tickets.insert(ticket);
            }
            None if regression_repaired(conn, key, seen)? => {}
            None if freeze_repaired
                && freeze.reproduced.as_ref().is_some_and(|report| {
                    report.commit == *commit && report.checks.contains(key)
                }) => {}
            None => return Ok(None),
        }
    }
    for ticket in repair_tickets {
        if !regression_stalls::is_owned_and_progressing(conn, &ticket, now)? {
            return Ok(None);
        }
    }
    Ok(Some(waiting_on_repair))
}

/// Whether `key`'s regression ticket closed with a landing after the failing tip was `seen`.
fn regression_repaired(conn: &Connection, key: &ResultKey, seen: Timestamp) -> Result<bool> {
    Ok(regressions::repaired_after(conn, key.check.as_str(), seen)?.is_some())
}

fn ticket_landed_at(conn: &Connection, ticket: &str) -> Result<Option<Timestamp>> {
    let landed_at: Option<Option<String>> = conn
        .query_row(
            "SELECT landed_at FROM tickets WHERE id = ?1",
            [ticket],
            |row| row.get(0),
        )
        .optional()?;
    landed_at
        .flatten()
        .map(|raw| {
            Timestamp::parse(&raw).map_err(|error| {
                StoreError::Invalid(format!("ticket {ticket} landed_at {raw:?}: {error}"))
            })
        })
        .transpose()
}
