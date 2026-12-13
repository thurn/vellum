//! One shared round can be in flight. When it finishes, the next poll considers
//! all landings still waiting and can nominate only the newest staging commit.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use crate::config::Candidate;
use crate::ids::Commit;
use crate::time::Timestamp;

/// One landing, identified by its last commit even if the ticket landed several commits.
/// A retried report for the same commit counts once at its earliest hub acceptance time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AcceptedLanding {
    pub commit: Commit,
    pub accepted_at: Timestamp,
}

/// An event that makes waiting for a larger batch unnecessary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EarlyCut {
    Repair,
    Revert,
    GreenRestored,
    Operator,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CandidateRound<'a> {
    Idle,
    /// This verifier is already running or cannot join the fleet's round.
    Busy,
    /// Another verifier started the round. Only eligible work still due on this
    /// machine may join that commit, even if staging has advanced.
    Pinned {
        commit: &'a Commit,
        work_due: bool,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct CandidateWindow<'a> {
    pub master: &'a Commit,
    pub staging: &'a Commit,
    /// Landings on the current staging history after master, in any order.
    pub pending: &'a [AcceptedLanding],
    pub round: CandidateRound<'a>,
    /// Retain the event until a round including it starts.
    pub urgent: Option<EarlyCut>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CandidateDecision {
    /// Use the existing continuous tip policy.
    Legacy,
    Wait,
    Busy,
    Join(Commit),
    Cut(Commit),
}

/// Decide from a snapshot taken at `now`. While busy, the caller keeps accepting landings
/// without queuing a candidate. On the first idle poll, either threshold or any urgent
/// event can cut the latest tip. Neither the authored time nor the commit time is used.
pub fn should_cut_candidate(
    policy: &Candidate,
    now: Timestamp,
    window: CandidateWindow<'_>,
) -> CandidateDecision {
    if !policy.enabled {
        return CandidateDecision::Legacy;
    }
    match window.round {
        CandidateRound::Pinned {
            commit,
            work_due: true,
        } if commit != window.master => {
            return CandidateDecision::Join(commit.clone());
        }
        CandidateRound::Busy | CandidateRound::Pinned { .. } => return CandidateDecision::Busy,
        CandidateRound::Idle => {}
    }
    if window.master == window.staging {
        return CandidateDecision::Wait;
    }
    if window.urgent.is_some() {
        return CandidateDecision::Cut(window.staging.clone());
    }
    let mut distinct = HashSet::new();
    let wait_ms = policy.max_wait_minutes.saturating_mul(60_000);
    for landing in window.pending {
        if landing.accepted_at > now || &landing.commit == window.master {
            continue;
        }
        distinct.insert(&landing.commit);
        if distinct.len() >= policy.landings
            || now.millis().abs_diff(landing.accepted_at.millis()) >= wait_ms
        {
            return CandidateDecision::Cut(window.staging.clone());
        }
    }
    CandidateDecision::Wait
}
