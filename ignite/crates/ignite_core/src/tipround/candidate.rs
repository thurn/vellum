//! One shared round can be in flight. When it finishes, the next poll considers
//! all landings still waiting and can nominate only the newest staging commit.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

use crate::config::{Candidate, Train};
use crate::ids::Commit;
use crate::time::{Timestamp, latest_pacific_boundary};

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
    /// A `staging` commit whose build checks passed follows the one whose build checks failed.
    BuildRestored,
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

#[derive(Clone, Copy, Debug)]
pub struct TrainWindow<'a> {
    /// Waiting receipts in staging integration order. While busy, omit the
    /// active train's membership. When idle, supply the reconciled history.
    pub pending: &'a [AcceptedLanding],
    /// The latest wall-clock boundary the hub cut or skipped while idle.
    pub last_handled_boundary: Option<Timestamp>,
    /// When reconciliation finished for the preceding train, including when
    /// staging already descended from shipped master.
    pub reconciled_at: Option<Timestamp>,
    pub busy: bool,
    /// An explicit activation event. The hub handles it once, on an idle poll.
    pub activate: bool,
    /// The caller has authorized an immediate cut.
    pub authorized_urgent: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrainDecision {
    Disabled,
    /// Record the boundary as handled, even when no receipts were eligible.
    Wait {
        boundary: Timestamp,
    },
    /// Keep only this missed boundary without marking it handled.
    Busy {
        pending_boundary: Option<Timestamp>,
    },
    Cut {
        /// The UTC instant identifies the Pacific slot across polls and restarts.
        boundary: Timestamp,
        cutoff: Timestamp,
        /// Last eligible receipt in integration order. The hub must verify that
        /// the cut descends from master and contains no later landing.
        through: Commit,
    },
}

/// Decide from an authoritative hub snapshot taken at `now` under a validated
/// policy. The hub records a cut's boundary when it reserves immutable membership.
pub fn should_cut_train(policy: &Train, now: Timestamp, window: TrainWindow<'_>) -> TrainDecision {
    if !policy.enabled {
        return TrainDecision::Disabled;
    }

    let boundary = latest_pacific_boundary(now, policy.interval_hours);
    let pending = distinct_receipts(window.pending);
    let due = window
        .last_handled_boundary
        .is_none_or(|last| boundary > last)
        && pending.first().is_some_and(|&(_, at)| at <= boundary);
    if window.busy {
        return TrainDecision::Busy {
            pending_boundary: due.then_some(boundary),
        };
    }

    let handled = window
        .last_handled_boundary
        .map_or(boundary, |last| last.max(boundary));
    let cutoff = if window.activate
        || window.authorized_urgent
        || (due && window.reconciled_at.is_some_and(|at| at > boundary))
    {
        now
    } else if due {
        boundary
    } else {
        return TrainDecision::Wait { boundary: handled };
    };

    // A later receipt can be accepted first, but taking that commit would also
    // take any earlier landing in its ancestry. Stop at the first late receipt.
    match pending.iter().take_while(|&&(_, at)| at <= cutoff).last() {
        Some(&(through, _)) => TrainDecision::Cut {
            boundary: handled,
            cutoff,
            through: through.clone(),
        },
        None => TrainDecision::Wait { boundary: handled },
    }
}

fn distinct_receipts(receipts: &[AcceptedLanding]) -> Vec<(&Commit, Timestamp)> {
    let mut positions = HashMap::new();
    let mut ordered: Vec<(&Commit, Timestamp)> = Vec::new();
    for receipt in receipts {
        let index = *positions.entry(&receipt.commit).or_insert(ordered.len());
        if let Some((_, at)) = ordered.get_mut(index) {
            *at = (*at).min(receipt.accepted_at);
        } else {
            ordered.push((&receipt.commit, receipt.accepted_at));
        }
    }
    ordered
}
