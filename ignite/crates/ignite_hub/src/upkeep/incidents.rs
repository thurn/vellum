//! A candidate can wait hours while checks are making progress. The hub
//! queues a repair only for repeated failure or an infrastructure failure
//! with no owner. It never files a ticket for somebody to wait.

use super::filing::{self, Filed, Filing, UPKEEP};
use super::signature::Signature;
use super::{Upkeep, clearing};
use crate::staging_landings::StagingRepo;
use ignite_core::protocol::tickets::{Operation, Status, TicketFields, TicketType};
use ignite_core::time::Timestamp;
use ignite_store::hub::{
    candidate_round, fleet, fleet_settings,
    incidents::{self, ACTIVE, Incident, RESOLVED, STALE},
    tickets,
};
use ignite_store::{Result, StoreError};
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::BTreeMap;

impl Upkeep {
    #[must_use]
    pub fn with_master(mut self, master: String) -> Self {
        self.master = Some(master);
        self
    }

    pub(super) fn incident_pass(
        &self,
        conn: &mut Connection,
        now: Timestamp,
    ) -> Result<Vec<Filed>> {
        let mut filed = Vec::new();
        let enabled = incidents::active(conn)?;
        for issue in incidents::outstanding(conn)? {
            let reference = self.staging.as_ref().zip(self.master.as_deref());
            let resolved = enabled && contains(conn, &issue, reference)?;
            // Never hold the write lock across a fetch. Reload the report in
            // case a verifier completed a round while we checked ancestry.
            let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            let Some(mut issue) = incidents::outstanding(&tx)?
                .into_iter()
                .find(|live| live.view.oldest == issue.view.oldest)
            else {
                continue;
            };
            let enabled = incidents::active(&tx)?;
            if !enabled || resolved || incidents::promoted(&tx, &issue.view.oldest)? {
                let reason = if enabled {
                    "Master contains the oldest landing."
                } else {
                    "Candidate recovery was disabled."
                };
                issue.resolve(&tx, now, reason)?;
                tx.commit()?;
                continue;
            }
            issue.refresh_repairs(&tx)?;
            incidents::observe_results(&tx, &mut issue, now)?;
            let mut unowned = issue
                .view
                .obstacles
                .iter()
                .any(|o| o.infrastructure && o.repair.is_none());
            let orphaned = orphaned(&tx, &issue)?;
            if !orphaned.is_empty() {
                unowned = true;
                let names: Vec<String> = orphaned
                    .iter()
                    .map(|(check, ticket)| format!("{check} ({ticket})"))
                    .collect();
                issue.view.resource = format!(
                    "failures whose regression tickets closed without a fix: {}",
                    names.join(", ")
                );
                issue.view.next_action =
                    "Fix or revert the failures that still hold master back.".into();
                if issue.view.ticket.is_none() {
                    issue.note(now, &format!("No ticket owns {}.", names.join(", ")));
                }
            }
            if now >= issue.view.deadline
                && issue
                    .inspected_at
                    .is_none_or(|last| now.seconds_since(last) >= STALE)
            {
                issue.inspected_at = Some(now);
                unowned |= inspect(&tx, &mut issue, now)?;
            }
            if let Some(id) = issue.view.ticket.clone()
                && tickets::load(&tx, &id)?.is_none_or(|ticket| {
                    ticket.status == Status::Closed
                        && ticket
                            .closed_at
                            .is_none_or(|closed_at| issue.stalled_after_close(closed_at, now))
                })
            {
                if issue.view.owner.as_deref() == Some(id.as_str()) {
                    issue.view.owner = None;
                }
                issue.view.ticket = None;
            }
            let escalate = issue.view.ticket.is_none()
                && (unowned
                    || (issue.view.empty_rounds >= super::freeze::STALLED_CANDIDATE_ROUNDS
                        && !(issue.running && now < issue.view.deadline)
                        && !all_obstacles_handled(&tx, &issue, now)?));
            issue.save(&tx, ACTIVE)?;
            tx.commit()?;
            if escalate && let Some(result) = escalate_once(conn, &issue, now)? {
                filed.push(result);
            }
        }
        for issue in incidents::closing(conn)? {
            close(conn, &issue, now)?;
        }
        Ok(filed)
    }
}

fn contains(
    conn: &Connection,
    issue: &Incident,
    reference: Option<(&StagingRepo, &str)>,
) -> Result<bool> {
    if incidents::promoted(conn, &issue.view.oldest)? {
        return Ok(true);
    }
    let Some((repo, master)) = reference else {
        return Ok(false);
    };
    let git_error = |e| StoreError::Invalid(format!("checking master ancestry: {e}"));
    let head = ignite_git::refs::remote_tip(&repo.repo, &repo.remote, master).map_err(git_error)?;
    // A newly accepted staging commit may not be in the hub checkout yet.
    if ignite_git::refs::is_ancestor(&repo.repo, &issue.view.oldest, &head).is_err() {
        ignite_git::refs::remote_tip(&repo.repo, &repo.remote, &repo.staging).map_err(git_error)?;
    }
    ignite_git::refs::is_ancestor(&repo.repo, &issue.view.oldest, &head).map_err(git_error)
}

/// The failing checks of the last completed round whose regression ticket closed with no
/// landed fix, such as one closed as not reproducible, each with that ticket.
///
/// On 2026-12-13 a worker ran one of 14 failing oracle checks on another machine, saw it pass
/// and closed its regression as not reproducible. The candidate still listed all 14 failures,
/// so `master` stayed put, but nothing owned them any more. Such a failure makes the incident
/// unowned, so the hub files its one priority zero ticket, which stays open until `master`
/// contains the oldest landing. A regression closed by a landed fix is left to the next round:
/// a failure that outlives the fix reopens it.
fn orphaned(conn: &Connection, issue: &Incident) -> Result<Vec<(String, String)>> {
    let mut query = conn.prepare_cached(
        "SELECT r.ticket FROM regressions r JOIN tickets t ON t.id = r.ticket
         WHERE r.check_name = ?1 AND t.status = 'closed'
           AND t.landed_at IS NULL AND t.landed IS NULL",
    )?;
    let mut found = Vec::new();
    for obstacle in &issue.view.obstacles {
        if obstacle.repair.is_some()
            || obstacle.infrastructure
            || ignite_core::tipround::shared::missing_result(&obstacle.cause)
        {
            continue;
        }
        let check = obstacle.check.as_str();
        if let Some(ticket) = query
            .query_row([check], |row| row.get::<_, String>(0))
            .optional()?
            && !found.iter().any(|(seen, _)| seen == check)
        {
            found.push((check.to_owned(), ticket));
        }
    }
    Ok(found)
}

/// Whether every obstacle from the last completed round is already handled without
/// needing a `candidate-incident` ticket: either an open regression ticket owns it,
/// a regression ticket already landed a fix after the failed candidate was seen or
/// pinned (within `STALE`), or it is a transient `Unreported` incomplete check that
/// has not yet persisted for `STALLED_CANDIDATE_ROUNDS` consecutive rounds.
fn all_obstacles_handled(conn: &Connection, issue: &Incident, now: Timestamp) -> Result<bool> {
    let v = &issue.view;
    if v.missing_results != 0 || v.obstacles.is_empty() {
        return Ok(false);
    }
    let failed_at = candidate_seen(conn, v.candidate.as_str())?
        .map_or_else(|| issue.pinned_at(), |seen| seen.min(issue.pinned_at()));
    let mut saw_transient_unreported = false;
    for obstacle in &v.obstacles {
        if obstacle.repair.is_some() {
            continue;
        }
        if incidents::is_transient_unreported(obstacle) {
            saw_transient_unreported = true;
            continue;
        }
        if !obstacle.infrastructure
            && !obstacle.broken_green
            && repaired_waiting(conn, obstacle.check.as_str(), failed_at, now)?
        {
            continue;
        }
        return Ok(false);
    }
    Ok(!saw_transient_unreported
        || issue.transient_unreported_rounds < super::freeze::STALLED_CANDIDATE_ROUNDS)
}

fn candidate_seen(conn: &Connection, commit: &str) -> Result<Option<Timestamp>> {
    let seen: Option<String> = conn
        .query_row(
            "SELECT seen FROM tips WHERE commit_sha = ?1",
            [commit],
            |row| row.get(0),
        )
        .optional()?;
    seen.as_deref().map(super::parse_time).transpose()
}

fn repaired_waiting(
    conn: &Connection,
    check: &str,
    failed_at: Timestamp,
    now: Timestamp,
) -> Result<bool> {
    let landed_at: Option<String> = conn
        .query_row(
            "SELECT t.landed_at FROM regressions r JOIN tickets t ON t.id = r.ticket
             WHERE r.check_name = ?1 AND t.status = 'closed' AND t.landed_at IS NOT NULL",
            [check],
            |row| row.get(0),
        )
        .optional()?;
    let Some(landed_at) = landed_at else {
        return Ok(false);
    };
    let landed_at = super::parse_time(&landed_at)?;
    Ok(landed_at > failed_at && now.seconds_since(landed_at) < STALE)
}

/// Check real owners and expire only this candidate's abandoned work.
/// A live machine's unexpired lease must survive a long compile.
fn inspect(conn: &Connection, issue: &mut Incident, now: Timestamp) -> Result<bool> {
    let v = &mut issue.view;
    let cutoff = now.plus_seconds(-STALE).to_string();
    let sha = v.candidate.as_str();
    let expired = conn.execute(
        "DELETE FROM tip_claims WHERE commit_sha=?1 AND
           (expires_at<=?2 OR NOT EXISTS (SELECT 1 FROM machines m
             WHERE m.id=tip_claims.machine AND m.last_seen>?3))",
        params![sha, now.to_string(), cutoff],
    )?;
    let leases = ignite_store::hub::leases::expire_tip(conn, sha, now, &cutoff)?;
    let (claims, listings): (u32, u32) = conn.query_row(
        "SELECT count(*), count(DISTINCT CASE WHEN EXISTS
          (SELECT 1 FROM listings l WHERE l.family=c.family) THEN family END)
         FROM tip_claims c WHERE commit_sha=?1",
        [sha],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let settings = fleet_settings::settings(conn)?;
    let stuck = fleet_settings::storage_stuck_map(conn)?;
    let hosts = candidate_round::retry_hosts(conn, now)?;
    let eligible = fleet::machines(conn)?.into_iter().find(|m| {
        hosts
            .iter()
            .any(|(os, name)| name.eq_ignore_ascii_case(&m.name) && os.as_str() == m.os)
            && fleet_settings::machine_online_and_active(m, &settings, &stuck, now)
    });
    let summary = format!(
        "Removed {expired} abandoned claims and {leases} leases. {claims} live grants cover {listings} listed families."
    );
    if let Some(machine) = eligible {
        let mut summary = summary;
        if let Some((at, capacity)) =
            ignite_store::hub::capacity::for_machine(conn, &machine.id, now)?
            && now.seconds_since(at) < STALE
        {
            use std::fmt::Write as _;
            let _ = write!(
                summary,
                " {} has {:.1} of {:.1} admitted cores free.",
                machine.name, capacity.free_cores, capacity.admit_cores
            );
        }
        if !issue.retried && candidate_round::retry(conn, &v.candidate, &machine.name)? {
            issue.retried = true;
            v.owner = Some(machine.name);
            v.next_action = "Retry on the assigned canonical verifier.".into();
        }
        issue.note(now, &summary);
        return Ok(false);
    }
    let missing = hosts
        .iter()
        .map(|(os, host)| format!("{host} ({os})"))
        .collect::<Vec<_>>()
        .join(", ");
    v.resource = format!("an unavailable canonical verifier among {missing}");
    v.next_action = "Restore a verifier for the required platform.".into();
    v.owner = None;
    if v.ticket.is_none() {
        issue.note(now, &summary);
    }
    Ok(true)
}

fn escalate_once(conn: &mut Connection, issue: &Incident, now: Timestamp) -> Result<Option<Filed>> {
    let v = &issue.view;
    if incidents::promoted(conn, &v.oldest)? || !incidents::active(conn)? {
        return Ok(None);
    }
    let title = format!("Candidate {} could not advance master", v.candidate);
    let body = format!(
        "Master is waiting on {}. The oldest outstanding landing is {}. \
        {} completed rounds promoted nothing. {} See the structured candidate timeline and \
        remaining checks in the ticket metadata.",
        v.resource, v.oldest, v.empty_rounds, v.next_action
    );
    let signature = Signature::of_subject(v.oldest.as_str(), "candidate-incident");
    let evidence = match closed_with_oldest(conn, &signature, v.oldest.as_str())? {
        Some(at) => format!("{}\nafter the close at {at}", v.oldest),
        None => v.oldest.to_string(),
    };
    let filing = Filing {
        signature,
        evidence,
        fields: TicketFields {
            priority: Some(0),
            ticket_type: Some(TicketType::Bug),
            title: Some(title),
            body: Some(body),
            labels: Some(vec!["incident".into(), "tier:high".into()]),
            metadata: Some(BTreeMap::from([(
                "candidate_incident".into(),
                serde_json::json!({
                    "rounds":issue.timeline,"evidence":v
                }),
            )])),
            ..TicketFields::default()
        },
        deps: Vec::new(),
        released: true,
        person: false,
        any_machine: false,
    };
    filing::file_with(
        conn,
        UPKEEP,
        &filing,
        now,
        |_| Ok(None),
        |tx| {
            if !incidents::active(tx)? || incidents::promoted(tx, &v.oldest)? {
                return Ok(false);
            }
            Ok(incidents::current(tx)?.is_some_and(|i| {
                i.view.oldest == v.oldest
                    && i.view.candidate == v.candidate
                    && i.view.ticket.is_none()
            }))
        },
        |tx, id| {
            if let Some(mut latest) = incidents::current(tx)? {
                latest.view.ticket = Some(id.to_owned());
                latest.view.owner.get_or_insert_with(|| id.to_owned());
                latest.note(now, "The hub filed one priority zero repair.");
                latest.save(tx, ACTIVE)?;
            }
            Ok(())
        },
    )
}

fn closed_with_oldest(
    conn: &Connection,
    signature: &Signature,
    oldest: &str,
) -> Result<Option<String>> {
    let key = signature.key();
    let newest: Option<(String, Option<String>, Option<String>)> = conn
        .query_row(
            "SELECT id, closed_at, metadata FROM tickets
             WHERE json_extract(metadata, '$.ignite_signature') = ?1 AND status = 'closed'
               AND NOT EXISTS (SELECT 1 FROM tickets newer
                 WHERE json_extract(newer.metadata, '$.ignite_signature') = ?1
                   AND newer.status != 'closed')
             ORDER BY created_at DESC, id DESC LIMIT 1",
            [key],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    let Some((id, closed_at, metadata)) = newest else {
        return Ok(None);
    };
    let metadata: BTreeMap<String, serde_json::Value> = match metadata {
        Some(json) => serde_json::from_str(&json).map_err(|error| {
            StoreError::Invalid(format!("candidate-incident metadata: {error}"))
        })?,
        None => BTreeMap::new(),
    };
    let held = filing::strings(&metadata, filing::SIGHTINGS_KEY)
        .iter()
        .any(|seen| seen.lines().next() == Some(oldest));
    Ok((held && !metadata.contains_key(filing::AUTO_CLOSED_KEY)).then(|| closed_at.unwrap_or(id)))
}

fn close(conn: &mut Connection, issue: &Incident, now: Timestamp) -> Result<()> {
    if let Some(id) = &issue.view.ticket
        && let Some(ticket) = tickets::load(conn, id)?
        && ticket.status != Status::Closed
    {
        let reason = issue
            .timeline
            .last()
            .map(|e| e.action.clone())
            .unwrap_or_default();
        let ops = vec![
            clearing::meta(
                id,
                BTreeMap::from([("candidate_timeline", serde_json::json!(issue.timeline))]),
                &[],
            ),
            Operation::Close {
                id: id.clone(),
                reason,
                include_ready: false,
            },
        ];
        if !clearing::apply(conn, &ticket, ops, now)? {
            return Ok(());
        }
    }
    issue.save(conn, RESOLVED)
}

#[cfg(test)]
#[path = "incident_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "incident_escalation_tests.rs"]
mod escalation_tests;
