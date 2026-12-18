//! Progress of a shared candidate, written in the transaction that pins
//! or releases it. A peer finishing twice cannot count as a second round.
//! Each transition consults the exact prefix that reached master.

use super::{candidate_round, results::parse};
use crate::{Result, StoreError};
use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit};
use ignite_core::time::Timestamp;
use ignite_core::tipround::{
    AcceptedLanding,
    shared::{MAX_OBSTACLES, Obstacle, Policy, Recovery, failed, missing_result},
};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

pub const STALE: f64 = 30.0 * 60.0;
pub const ACTIVE: &str = "active";
pub const RESOLVED: &str = "resolved";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Incident {
    pub view: Recovery,
    pub retried: bool,
    #[serde(default)]
    pub inspected_at: Option<Timestamp>,
    pub running: bool,
    pinned_at: Timestamp,
    #[serde(default)]
    last_empty_round_at: Option<Timestamp>,
    #[serde(default)]
    last_failed_candidate: Option<Commit>,
    #[serde(default)]
    pub transient_unreported_rounds: u32,
    completed_cpu_s: f64,
    pub timeline: Vec<Event>,
    /// Only a poll at a descendant on this first-parent chain establishes
    /// advancement when a master push preceded its verification report.
    path: Vec<Commit>,
    /// Collect each verifier's terminal report until the last peer settles.
    pending: Vec<Obstacle>,
    // Two platforms can report the same obstacle. Deduplicating the display
    // must not let a pass on one platform clear the other platform's failure.
    #[serde(default)]
    platforms: BTreeMap<CheckName, BTreeSet<Os>>,
    #[serde(default)]
    pending_platforms: BTreeMap<CheckName, BTreeSet<Os>>,
    #[serde(default)]
    pending_missing: u64,
    #[serde(default)]
    pending_omitted: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub candidate: Commit,
    pub at: Timestamp,
    pub action: String,
}

pub fn enabled(policy: &Policy) -> bool {
    policy.train.is_none() && policy.candidate.enabled && policy.candidate.revert_first
}

pub fn active(conn: &Connection) -> Result<bool> {
    Ok(candidate_round::policy(conn)?.as_ref().is_some_and(enabled))
}

fn invalid(e: &serde_json::Error) -> StoreError {
    StoreError::Invalid(format!("incident: {e}"))
}

fn load(conn: &Connection, state: &str) -> Result<Vec<Incident>> {
    let mut stmt = conn.prepare_cached("SELECT details FROM incidents WHERE state=?1 LIMIT 64")?;
    stmt.query_map([state], |row| row.get::<_, String>(0))?
        .map(|row| {
            let mut issue: Incident = serde_json::from_str(&row?).map_err(|e| invalid(&e))?;
            // A previous hub could save a whole waiting list in either field.
            // Project it before serving the very first read after an upgrade.
            if issue
                .view
                .obstacles
                .iter()
                .chain(&issue.pending)
                .any(missing)
            {
                issue.refresh_repairs(conn)?;
            }
            Ok(issue)
        })
        .collect()
}

pub fn outstanding(conn: &Connection) -> Result<Vec<Incident>> {
    load(conn, ACTIVE)
}

pub fn closing(conn: &Connection) -> Result<Vec<Incident>> {
    load(conn, "closing")
}

pub fn promoted(conn: &Connection, oldest: &Commit) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM promoted_commits WHERE commit_sha=?1)
                    OR EXISTS(SELECT 1 FROM tips WHERE commit_sha=?1 AND state='verified')",
        [oldest.as_str()],
        |row| row.get(0),
    )?)
}

pub fn current(conn: &Connection) -> Result<Option<Incident>> {
    if !active(conn)? {
        return Ok(None);
    }
    for mut incident in outstanding(conn)? {
        if !promoted(conn, &incident.view.oldest)? {
            incident.refresh_repairs(conn)?;
            return Ok(Some(incident));
        }
    }
    Ok(None)
}

impl Incident {
    /// A repair may have been filed or closed while the round was waiting.
    pub fn refresh_repairs(&mut self, conn: &Connection) -> Result<()> {
        let v = &mut self.view;
        let open = repairs(conn)?;
        summarize(
            &mut v.obstacles,
            &open,
            &mut v.missing_results,
            &mut v.omitted_obstacles,
        );
        summarize(
            &mut self.pending,
            &open,
            &mut self.pending_missing,
            &mut self.pending_omitted,
        );
        let open_ticket = match &v.ticket {
            Some(id)
                if conn.query_row(
                    "SELECT EXISTS (SELECT 1 FROM tickets WHERE id = ?1 AND status != 'closed')",
                    [id.as_str()],
                    |row| row.get::<_, bool>(0),
                )? =>
            {
                Some(id.clone())
            }
            _ => None,
        };
        v.owner = v
            .obstacles
            .iter()
            .find_map(|block| block.repair.clone())
            .or(open_ticket);
        Ok(())
    }

    pub fn note(&mut self, now: Timestamp, action: &str) {
        if self.timeline.len() >= 32 {
            self.timeline.remove(0);
        }
        self.timeline.push(Event {
            at: now,
            candidate: self.view.candidate.clone(),
            action: action.to_owned(),
        });
    }

    pub fn save(&self, conn: &Connection, state: &str) -> Result<()> {
        let v = &self.view;
        let mut keys: Vec<_> = v.obstacles.iter().map(|o| o.check.as_str()).collect();
        keys.sort_unstable();
        keys.dedup();
        let signature = if keys.is_empty() {
            v.resource.clone()
        } else {
            let mut hash = Sha256::new();
            for key in keys {
                hash.update((key.len() as u64).to_le_bytes());
                hash.update(key.as_bytes());
            }
            format!("sha256:{:x}", hash.finalize())
        };
        // Keep one active diagnosis per stall. A late close can race a new
        // pin, so it may only replace the diagnosis it started closing.
        conn.execute(
            "DELETE FROM incidents
              WHERE oldest_outstanding_landing=?1 AND failure_signature!=?2
                AND (state='active' AND ?3!='resolved' OR state='closing' AND ?3='resolved')",
            params![v.oldest.as_str(), signature, state],
        )?;
        conn.execute(
            "INSERT INTO incidents (oldest_outstanding_landing, failure_signature, state,
                    owner, last_evidence_at, empty_rounds, details)
             VALUES (?1,?2,?3,?4,?5,?6,?7)
             ON CONFLICT(oldest_outstanding_landing, failure_signature) DO UPDATE SET
                failure_signature=excluded.failure_signature,state=excluded.state,
                owner=excluded.owner,last_evidence_at=excluded.last_evidence_at,
                empty_rounds=excluded.empty_rounds,details=excluded.details",
            params![
                v.oldest.as_str(),
                signature,
                state,
                v.owner,
                v.last_evidence_at.to_string(),
                v.empty_rounds,
                serde_json::to_string(self).map_err(|e| invalid(&e))?
            ],
        )?;
        Ok(())
    }

    pub fn resolve(&mut self, conn: &Connection, now: Timestamp, reason: &str) -> Result<()> {
        self.note(now, reason);
        self.save(
            conn,
            if self.view.ticket.is_some() {
                "closing"
            } else {
                RESOLVED
            },
        )
    }

    fn evidence(&mut self, at: Timestamp) {
        if at > self.view.last_evidence_at {
            self.view.last_evidence_at = at;
            self.view.deadline = at.plus_seconds(STALE);
        }
    }

    // Older reports kept the last failed commit and time only in the timeline.
    fn last_failure(&self) -> Option<&Event> {
        self.timeline
            .iter()
            .rev()
            .find(|event| event.action.starts_with("No prefix advanced."))
    }

    fn last_empty_round_at(&self) -> Option<Timestamp> {
        self.last_empty_round_at
            .or_else(|| self.last_failure().map(|event| event.at))
    }

    /// When the current candidate was pinned.
    pub fn pinned_at(&self) -> Timestamp {
        self.pinned_at
    }

    /// Only the history through the selected commit is evidence of a repair.
    /// A budget retry can select an earlier commit than the staging tip.
    pub fn includes_repair(&self, fix: &str) -> bool {
        let Some(failure) = self
            .last_failed_candidate
            .as_ref()
            .or_else(|| self.last_failure().map(|event| &event.candidate))
        else {
            return false;
        };
        let Some(pin) = self.path.iter().position(|sha| sha == &self.view.candidate) else {
            return false;
        };
        let prefix = &self.path[..=pin];
        prefix
            .iter()
            .position(|sha| sha == failure)
            .is_some_and(|bad| prefix[bad + 1..].iter().any(|sha| sha.as_str() == fix))
    }

    pub fn failed_platforms(&self, check: &CheckName) -> Option<&BTreeSet<Os>> {
        self.platforms.get(check)
    }

    /// A peer can report a blocker before the last verifier releases the pin.
    pub fn pending_obstacles(&self) -> &[Obstacle] {
        &self.pending
    }

    /// Whether this incident has fresh evidence of being stuck after a prior
    /// incident ticket closed at `closed_at`: either a candidate pinned at or
    /// after `closed_at` finished without advancing `master` (and no newer
    /// candidate is currently running), or `STALE` seconds have passed since
    /// `closed_at` with no progress past `deadline`.
    pub fn stalled_after_close(&self, closed_at: Timestamp, now: Timestamp) -> bool {
        let round_failed_after = !self.running
            && self.pinned_at >= closed_at
            && self.last_empty_round_at().is_some_and(|at| at > closed_at);
        let timed_out_after = now.seconds_since(closed_at) >= STALE && now >= self.view.deadline;
        round_failed_after || timed_out_after
    }
}

pub(super) fn advance(conn: &Connection, master: &Commit, now: Timestamp) -> Result<()> {
    for mut issue in outstanding(conn)? {
        if issue.path.contains(master) || promoted(conn, &issue.view.oldest)? {
            issue.resolve(conn, now, "Master contains the oldest outstanding landing.")?;
        }
    }
    Ok(())
}

/// Only a genuine new pin starts a round. In particular, another verifier
/// reading the same staging history cannot move the last evidence time.
pub(super) fn start(
    conn: &Connection,
    master: &Commit,
    history: &[Commit],
    landing: Option<&AcceptedLanding>,
    candidate: &Commit,
    now: Timestamp,
) -> Result<()> {
    let oldest = landing.map_or_else(|| history.first().unwrap_or(candidate), |l| &l.commit);
    if promoted(conn, oldest)? {
        return Ok(());
    }
    let mut issue = match current(conn)? {
        Some(issue) => issue,
        None => Incident {
            view: Recovery {
                oldest: oldest.clone(),
                accepted_at: landing.map_or(now, |l| l.accepted_at),
                master: master.clone(),
                candidate: candidate.clone(),
                last_evidence_at: now,
                owner: None,
                obstacles: Vec::new(),
                missing_results: 0,
                omitted_obstacles: 0,
                resource: "required checks".into(),
                next_action: String::new(),
                deadline: now.plus_seconds(STALE),
                estimated_reserved_finish_at: None,
                empty_rounds: 0,
                ticket: None,
                build_broken_at: None,
                broken_commit: None,
            },
            retried: false,
            inspected_at: None,
            running: false,
            pinned_at: now,
            last_empty_round_at: None,
            last_failed_candidate: None,
            transient_unreported_rounds: 0,
            completed_cpu_s: 0.0,
            timeline: Vec::new(),
            pending: Vec::new(),
            platforms: BTreeMap::new(),
            pending_platforms: BTreeMap::new(),
            pending_missing: 0,
            pending_omitted: 0,
            path: Vec::new(),
        },
    };
    let Some(index) = history.iter().position(|sha| sha == &issue.view.oldest) else {
        return Ok(());
    };
    issue.path = history[index..].to_vec();
    issue.view.master = master.clone();
    issue.view.candidate = candidate.clone();
    issue.view.next_action = "Verify the remaining candidate checks.".into();
    issue.running = true;
    issue.pinned_at = now;
    issue.completed_cpu_s = 0.0;
    issue.view.estimated_reserved_finish_at = None;
    issue.pending.clear();
    issue.pending_platforms.clear();
    issue.pending_missing = 0;
    issue.pending_omitted = 0;
    issue.note(now, "The hub pinned this candidate.");
    issue.save(conn, ACTIVE)
}

fn repairs(conn: &Connection) -> Result<HashMap<String, String>> {
    let mut query = conn.prepare_cached(
        "SELECT r.check_name, r.ticket FROM regressions r JOIN tickets t ON r.ticket=t.id
         WHERE r.state IN ('open','reopened') AND t.status!='closed'",
    )?;
    Ok(query
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?)
}

/// Whether `obstacle` is a non-infrastructure `Unreported` incomplete check,
/// such as a check dropped when a verifier daemon restarted mid-round.
pub fn is_transient_unreported(obstacle: &Obstacle) -> bool {
    !obstacle.infrastructure
        && !obstacle.broken_build
        && !failed(&obstacle.cause)
        && !missing_result(&obstacle.cause)
        && obstacle.cause.ends_with("(Unreported)")
}

fn missing(block: &Obstacle) -> bool {
    missing_result(&block.cause)
        && block.inputs.is_empty()
        && !block.broken_build
        && !block.infrastructure
        && block.repair.is_none()
}

/// Count only reports with no verdict or action. In particular a build
/// failure and an open repair must remain visible even with no input paths.
fn summarize(
    blocks: &mut Vec<Obstacle>,
    open: &HashMap<String, String>,
    total: &mut u64,
    omitted: &mut u32,
) {
    let mut missing_count = 0;
    blocks.retain_mut(|block| {
        block.repair = open.get(block.check.as_str()).cloned();
        if !missing(block) {
            return true;
        }
        missing_count += 1;
        if missing_count <= MAX_OBSTACLES {
            return true;
        }
        *omitted = omitted.saturating_add(1);
        false
    });
    // The count includes the retained examples. Do not count those again
    // each time the hub reads a report or refreshes its repair owners.
    *total = (*total).max(missing_count as u64);
}

/// `omitted` counts the obstacles the verifier left out of `obstacles` (see `MAX_OBSTACLES`).
pub(super) fn blocked(
    conn: &Connection,
    commit: &Commit,
    platform: Os,
    obstacles: &[Obstacle],
    omitted: u32,
) -> Result<()> {
    let Some(mut issue) = current(conn)?.filter(|i| &i.view.candidate == commit && i.running)
    else {
        return Ok(());
    };
    let open = repairs(conn)?;
    let mut seen: HashSet<_> = issue.pending.iter().cloned().collect();
    let mut samples = issue.pending.iter().filter(|b| missing(b)).count();
    // A current verifier sends only a sample of its missing results and counts the rest.
    issue.pending_missing += u64::from(omitted);
    issue.pending_omitted = issue.pending_omitted.saturating_add(omitted);
    for obstacle in obstacles {
        let repair = open.get(obstacle.check.as_str());
        if repair.is_none() && missing(obstacle) {
            issue.pending_missing += 1;
            if samples >= MAX_OBSTACLES {
                issue.pending_omitted = issue.pending_omitted.saturating_add(1);
                continue;
            }
            samples += 1;
        }
        if failed(&obstacle.cause) || obstacle.infrastructure {
            issue
                .pending_platforms
                .entry(obstacle.check.clone())
                .or_default()
                .insert(platform);
        }
        let mut block = obstacle.clone();
        block.repair = repair.cloned();
        if seen.insert(block.clone()) {
            issue.pending.push(block);
        }
    }
    issue.save(conn, ACTIVE)
}

/// Only the last required verifier can release a pin. A partial promotion
/// already in the exact prefix table ends the streak instead of adding to it.
pub(super) fn finished(
    conn: &Connection,
    commit: &Commit,
    broken: bool,
    now: Timestamp,
) -> Result<()> {
    let Some(mut issue) = current(conn)?.filter(|i| &i.view.candidate == commit && i.running)
    else {
        return Ok(());
    };
    issue.running = false;
    issue.last_empty_round_at = Some(now);
    issue.last_failed_candidate = Some(commit.clone());
    issue.view.estimated_reserved_finish_at = None;
    let v = &mut issue.view;
    v.empty_rounds = v.empty_rounds.saturating_add(1);
    let mut obstacles = std::mem::take(&mut issue.pending);
    if obstacles.iter().any(|o| o.broken_build) {
        v.build_broken_at.get_or_insert(now);
        v.broken_commit = Some(commit.clone());
    } else {
        obstacles.extend(v.obstacles.drain(..).filter(|o| o.broken_build));
    }
    v.obstacles = obstacles;
    issue.platforms = std::mem::take(&mut issue.pending_platforms);
    v.missing_results = std::mem::take(&mut issue.pending_missing);
    v.omitted_obstacles = std::mem::take(&mut issue.pending_omitted);
    let transient_unreported = !broken
        && v.missing_results == 0
        && !v.obstacles.is_empty()
        && v.obstacles
            .iter()
            .all(|o| is_transient_unreported(o) || o.repair.is_some())
        && v.obstacles.iter().any(is_transient_unreported);
    if transient_unreported {
        issue.transient_unreported_rounds = issue.transient_unreported_rounds.saturating_add(1);
    } else {
        issue.transient_unreported_rounds = 0;
    }
    v.resource = v.obstacles.iter().find(|b| !missing(b)).map_or_else(
        || {
            if broken {
                "machine build failure".into()
            } else if v.missing_results != 0 {
                format!("{} missing results", v.missing_results)
            } else {
                "incomplete round".into()
            }
        },
        |o| format!("{} ({})", o.check, o.cause),
    );
    v.next_action = "Verify the next repair or retry abandoned work.".into();
    v.owner = v
        .obstacles
        .iter()
        .find_map(|o| o.repair.clone())
        .or_else(|| v.ticket.clone());
    let action = format!("No prefix advanced. The blocker was {}.", v.resource);
    issue.note(now, &action);
    issue.save(conn, ACTIVE)
}

/// Command records are server-side observations of results. Never extend
/// the deadline for machine heartbeats, grants, polls or lease renewals.
pub fn observe_progress(
    conn: &Connection,
    issue: &mut Incident,
    now: Timestamp,
) -> Result<Option<Timestamp>> {
    let v = &issue.view;
    let (at, cpu): (Option<String>, f64) = conn.query_row(
        "SELECT max(at), coalesce(sum(cpu_s),0.0) FROM records WHERE class='tip' AND verb IN ('tip','build')
           AND commit_sha=?1 AND outcome IN ('pass','fail')
         AND at>?2 AND at<=?3",
        params![
            v.candidate.as_str(),
            v.last_evidence_at.max(issue.pinned_at).to_string(),
            now.to_string()
        ],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let at: Option<Timestamp> = at
        .map(|value| parse("candidate result", &value))
        .transpose()?;
    issue.completed_cpu_s += cpu;
    if let Some(observed) = at {
        issue.evidence(observed);
    }
    Ok(at)
}

/// Upkeep also estimates completion. Dispatch only needs the deadline, so
/// it can skip loading the verifier's reservations for every machine asking.
pub fn observe_results(
    conn: &Connection,
    issue: &mut Incident,
    now: Timestamp,
) -> Result<Option<Timestamp>> {
    let at = observe_progress(conn, issue, now)?;
    let v = &issue.view;
    let latest = v.last_evidence_at;
    let elapsed = latest.seconds_since(issue.pinned_at);
    issue.view.estimated_reserved_finish_at = if issue.running
        && issue.completed_cpu_s > 0.0
        && elapsed > 0.0
        && now.seconds_since(latest) < STALE
        && let Some(status) = candidate_round::status(conn)?
        && status.pinned.as_ref() == Some(&v.candidate)
    {
        let remaining = status.reserved_cpu_s - issue.completed_cpu_s;
        let seconds = remaining * elapsed / issue.completed_cpu_s;
        // A very short first command can give an implausibly low
        // throughput. Suppress projections beyond a day.
        (0.0..=86400.0)
            .contains(&seconds)
            .then(|| latest.plus_seconds(seconds))
            .filter(|end| end > &now)
    } else {
        None
    };
    Ok(at)
}

/// A newer SHA alone cannot clear a broken workspace. The assigned
/// verifier must first account for all build listings at the new candidate.
pub(super) fn restored(conn: &Connection, commit: &Commit, now: Timestamp) -> Result<()> {
    if let Some(mut issue) = current(conn)?
        && &issue.view.candidate == commit
        && issue.view.build_broken_at.is_some()
    {
        issue.view.build_broken_at = None;
        issue.view.broken_commit = None;
        issue.view.obstacles.retain(|o| !o.broken_build);
        issue.note(now, "All required build checks passed at the candidate.");
        issue.save(conn, ACTIVE)?;
    }
    Ok(())
}
