//! What a train owes from an earlier one: the staging adaptation of a repair that shipped on
//! `master` while `staging` still lacked it.
//!
//! A repair that does not apply to `staging` gets an adaptation ticket. The next train used to
//! wait for that ticket before it was cut, and train 33 waited 226 minutes on December 23, 2026.
//! Now the next train is cut without the adaptation and records it here. The train cannot be
//! promoted until the adaptation has landed on `staging` and is on the train too, because
//! `master` would otherwise lose the repair.

use serde::{Deserialize, Serialize};

use super::{BranchDisposition, Disposition, Phase, Record, TrainId};
use crate::ids::{Commit, TicketId};
use crate::protocol::hub::ResultKey;

/// How long after a train's promotion its join with `staging` waits for open adaptations.
pub const ADAPTATION_WAIT_SECONDS: f64 = 20.0 * 60.0;

/// One adaptation that was still open when the train was cut.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwedAdaptation {
    /// The train that shipped the repair.
    pub train: TrainId,
    /// The repair's commit on that train.
    pub source: Commit,
    /// The ticket that adapts the repair to `staging`.
    pub ticket: TicketId,
    /// The checks the repair fixed. This train must pass each of them, and never defers one.
    pub checks: Vec<ResultKey>,
    pub state: OwedState,
}

/// Where an owed adaptation stands on the train that owes it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OwedState {
    /// It has not landed on `staging`, or it has and no verifier has applied it to the train.
    Open,
    /// It landed on `staging` as `receipt`, and the train at `head` contains its change.
    Carried { receipt: Commit, head: Commit },
    /// It landed on `staging` as `receipt`, but its patch conflicted in `files` with the train
    /// at `head`. The train then needs a repair of its own until the owed checks pass.
    Conflicted {
        receipt: Commit,
        head: Commit,
        files: Vec<String>,
    },
}

impl OwedAdaptation {
    pub fn is_open(&self) -> bool {
        self.state == OwedState::Open
    }

    /// The adaptation's landing on `staging`, once the train has dealt with it.
    pub fn receipt(&self) -> Option<&Commit> {
        match &self.state {
            OwedState::Open => None,
            OwedState::Carried { receipt, .. } | OwedState::Conflicted { receipt, .. } => {
                Some(receipt)
            }
        }
    }

    pub fn covers(&self, key: &ResultKey) -> bool {
        self.checks
            .iter()
            .any(|owed| owed.check == key.check && owed.platform == key.platform)
    }

    /// One sentence for `ignite train show` and the dashboard.
    pub fn describe(&self) -> String {
        const NAMED: usize = 3;
        let subject = format!(
            "adaptation {} of train {}'s repair {}",
            self.ticket, self.train.0, self.source
        );
        let mut checks = self
            .checks
            .iter()
            .take(NAMED)
            .map(|key| key.check.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        if self.checks.len() > NAMED {
            checks = format!("{checks} and {} more", self.checks.len() - NAMED);
        }
        if checks.is_empty() {
            checks = "no check".into();
        }
        match &self.state {
            OwedState::Open => format!(
                "Owes {subject}. It cannot be promoted until the adaptation lands on staging and \
                 is applied to the train. It must pass {checks}."
            ),
            OwedState::Carried { receipt, head } => format!(
                "Carries {subject}, landed on staging as {receipt}, at {head}. It must pass \
                 {checks}."
            ),
            OwedState::Conflicted { receipt, files, .. } => format!(
                "Could not apply {subject}, landed on staging as {receipt}, because it conflicts \
                 in {}. It must pass {checks}.",
                files.join(", ")
            ),
        }
    }
}

impl Record {
    /// What the train owes from earlier ones or, once it is complete, which of its own
    /// `dispositions` it left to the next train. One sentence each.
    pub fn owed_lines<'a>(
        &self,
        dispositions: impl Iterator<Item = &'a Disposition>,
    ) -> Vec<String> {
        if self.phase != Phase::Complete {
            return self.owed.iter().map(OwedAdaptation::describe).collect();
        }
        dispositions
            .filter_map(|d| match &d.staging {
                BranchDisposition::Adaptation(ticket) => Some(format!(
                    "Left adaptation {ticket} of repair {} to the next train.",
                    d.source
                )),
                _ => None,
            })
            .collect()
    }

    /// Whether an adaptation this train owes is still missing from it.
    pub fn owes(&self) -> bool {
        self.owed.iter().any(OwedAdaptation::is_open)
    }

    /// Whether `key` is a check that an owed adaptation's repair fixed. Its failure needs no
    /// culprit: the cut lacks a repair that `master` has, so a search would blame the cut's
    /// first landing.
    pub fn owes_check(&self, key: &ResultKey) -> bool {
        self.owed.iter().any(|owed| owed.covers(key))
    }
}
