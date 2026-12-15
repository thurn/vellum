//! A candidate can wait hours while checks are making progress. The hub
//! queues a repair for repeated stalls or a failed check
//! with no owner. It never files a ticket for somebody to wait.

use super::filing::{self, Filed, Filing, UPKEEP};
use super::signature::Signature;
use super::{Upkeep, clearing};
use crate::staging_landings::StagingRepo;
use ignite_core::protocol::hub::CheckState;
use ignite_core::protocol::tickets::{
    JUSTICIAR_LABEL, Operation, Status, TicketFields, TicketType,
};
use ignite_core::time::Timestamp;
use ignite_store::hub::{
    candidate_round, check_state, fleet, fleet_settings,
    incidents::{self, ACTIVE, Incident, RESOLVED, STALE},
    tickets, train,
};
use ignite_store::{Result, StoreError};
use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

#[path = "incident_wait.rs"]
mod wait;
pub(crate) use wait::parked;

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
        let mut filed = super::train_repairs::pass(conn, now)?;
        filed.extend(escalate_train(conn, now)?);
        let enabled = incidents::active(conn)?;
        for issue in incidents::outstanding(conn)? {
            let reference = self.staging.as_ref().zip(self.master.as_deref());
            let resolved = enabled && contains(conn, &issue, reference)?;
            // Never hold the write lock across a fetch. Reload the report in
            // case a verifier completed a round while we checked ancestry.
            let mut tx =
                conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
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
            let verifying = wait::progressing(&tx, &mut issue, now)?;
            if verifying {
                issue.view.resource = wait::VERIFYING.into();
                issue.view.next_action = "Verify the remaining candidate checks.".into();
            } else if issue.view.resource == wait::VERIFYING && now >= issue.view.deadline {
                issue.view.resource = "a stalled candidate verifier".into();
                issue.view.next_action = "Inspect the verifier and retry abandoned work.".into();
            }
            let mut unowned = issue
                .view
                .obstacles
                .iter()
                .any(|o| o.infrastructure && o.repair.is_none());
            let orphaned = orphaned(&tx, &issue, now)?;
            if !orphaned.is_empty() {
                unowned = true;
                let names = orphaned.join(", ");
                let resource = format!("failing checks with no open repair ticket: {names}");
                if issue.view.ticket.is_none() && issue.view.resource != resource {
                    issue.note(now, &format!("No ticket owns {names}."));
                }
                issue.view.resource = resource;
                issue.view.next_action =
                    "Fix or revert the failures that still hold master back.".into();
            }
            if now >= issue.view.deadline
                && issue
                    .inspected_at
                    .is_none_or(|last| now.seconds_since(last) >= STALE)
            {
                issue.inspected_at = Some(now);
                unowned |= inspect(&tx, &mut issue, now)?;
            }
            if let Some(id) = issue.view.ticket.clone() {
                match tickets::load(&tx, &id)? {
                    None => {
                        if issue.view.owner.as_deref() == Some(id.as_str()) {
                            issue.view.owner = None;
                        }
                        issue.view.ticket = None;
                    }
                    Some(ticket) if ticket.status == Status::Closed => {
                        // A closed ticket no longer owns the stall even while we keep
                        // `view.ticket` to avoid re-escalating before `stalled_after_close`.
                        if issue.view.owner.as_deref() == Some(id.as_str()) {
                            issue.view.owner = None;
                        }
                        if ticket
                            .closed_at
                            .is_none_or(|closed_at| issue.stalled_after_close(closed_at, now))
                        {
                            issue.view.ticket = None;
                        }
                    }
                    Some(ticket) if ticket.status == Status::Open => {
                        wait::refresh_ticket(&mut tx, &issue, &ticket, now)?;
                    }
                    Some(_) => {}
                }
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

fn escalate_train(conn: &mut Connection, now: Timestamp) -> Result<Option<Filed>> {
    let Some(record) = train::status(conn)?
        .active
        .filter(|record| now >= record.escalate_at)
    else {
        return Ok(None);
    };
    let id = record.pin.train.0;
    let blocker = record
        .blocked
        .as_deref()
        .map_or_else(String::new, |reason| {
            format!("\n\nThe hub reported this blocker. {reason}")
        });
    let filing = Filing {
        signature: Signature::of_subject(&id.to_string(), "release-train-stall"),
        evidence: record.started_at.to_string(),
        fields: TicketFields {
            title: Some(format!("Release train {id} has been active for six hours")),
            body: Some(format!(
                "Release train {id} has been active for six hours without finishing. The head \
                 was {} when upkeep filed this ticket. Inspect the current phase and its \
                 verifier and repair owners. Resolve an unowned blocker, or restore an abandoned \
                 operation using its saved intent and remote observation.{blocker}",
                record.pin.head,
            )),
            priority: Some(0),
            ticket_type: Some(TicketType::Bug),
            labels: Some(vec![JUSTICIAR_LABEL.into(), "tier:high".into()]),
            ..TicketFields::default()
        },
        deps: Vec::new(),
        released: true,
        person: false,
        any_machine: false,
    };
    Ok(Some(filing::file(conn, UPKEEP, &filing, now)?))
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

/// A verifier can finish a round without ever filing a regression. A worker can also
/// close a regression as not reproducible while the candidate still fails. In either
/// case, name the checks the incident must own until master moves. Give a landed fix
/// time to reach the next candidate.
fn orphaned(conn: &Connection, issue: &Incident, now: Timestamp) -> Result<Vec<String>> {
    let failed_at = candidate_seen(conn, issue.view.candidate.as_str())?
        .map_or_else(|| issue.pinned_at(), |seen| seen.min(issue.pinned_at()));
    let mut query = conn.prepare_cached(
        "SELECT r.ticket FROM regressions r JOIN tickets t ON t.id = r.ticket
         WHERE r.check_name = ?1 AND t.status = 'closed'
           AND t.landed_at IS NULL AND t.landed IS NULL",
    )?;
    let mut found = BTreeMap::new();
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
        {
            found.insert(check, format!("{check} (closed ticket {ticket})"));
        } else if ignite_core::tipround::shared::failed(&obstacle.cause)
            && check_state::state(conn, check)? != Some(CheckState::Off)
            && (obstacle.broken_green || !repaired_waiting(conn, check, failed_at, now)?)
        {
            found.insert(check, check.to_owned());
        }
    }
    Ok(found.into_values().collect())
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
    // Bisection and preflight produce results at other commits. The candidate's
    // deadline can expire while its verifier is still building a proposed revert.
    // Retrying that machine would revoke the attempt needed for the next probe.
    let active = super::freeze::candidate_active_rounds(conn, &v.candidate, now)?;
    let eligible = fleet::machines(conn)?
        .into_iter()
        .filter(|m| {
            hosts
                .iter()
                .any(|(os, name)| name.eq_ignore_ascii_case(&m.name) && os.as_str() == m.os)
                && fleet_settings::machine_online_and_active(m, &settings, &stuck, now)
        })
        .min_by_key(|m| active.contains_key(&m.id));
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
        if !issue.retried
            && !active.contains_key(&machine.id)
            && candidate_round::retry(conn, &v.candidate, &machine.name)?
        {
            issue.retried = true;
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
    if v.ticket.is_none() {
        issue.note(now, &summary);
    }
    Ok(true)
}

fn report(issue: &Incident) -> TicketFields {
    let v = &issue.view;
    let title = format!("Candidate {} could not advance master", v.candidate);
    let body = format!(
        "Master is waiting on {}. The oldest outstanding landing is {}. \
        {} completed rounds promoted nothing. {} See the structured candidate timeline and \
        remaining checks in the ticket metadata.",
        v.resource, v.oldest, v.empty_rounds, v.next_action
    );
    TicketFields {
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
    }
}

fn escalate_once(conn: &mut Connection, issue: &Incident, now: Timestamp) -> Result<Option<Filed>> {
    let v = &issue.view;
    if incidents::promoted(conn, &v.oldest)? || !incidents::active(conn)? {
        return Ok(None);
    }
    let signature = Signature::of_subject(v.oldest.as_str(), "candidate-incident");
    // A timeout used to turn the last close time into new evidence every
    // half hour, even when the verifier had reported nothing since. A new
    // pin still carries the previous round's failures. Count only completed
    // rounds and changes to the blocker, such as losing the verifier.
    // Hash the resource because it can list thousands of failing checks.
    let evidence = format!(
        "{}\nround {} blocker {}",
        v.oldest,
        v.empty_rounds,
        super::hex(&Sha256::digest(v.resource.as_bytes()))
    );
    let filing = Filing {
        signature,
        evidence,
        fields: report(issue),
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
                    && i.view.empty_rounds == v.empty_rounds
                    && i.view.resource == v.resource
                    && i.view.ticket.is_none()
            }))
        },
        |tx, id| {
            if let Some(mut latest) = incidents::current(tx)? {
                latest.view.ticket = Some(id.to_owned());
                latest.view.owner = latest
                    .view
                    .obstacles
                    .iter()
                    .find_map(|block| block.repair.clone())
                    .or_else(|| Some(id.to_owned()));
                latest.note(now, "The hub filed one priority zero repair.");
                latest.save(tx, ACTIVE)?;
            }
            Ok(())
        },
    )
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
pub(super) mod escalation_tests;
