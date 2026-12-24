//! `POST /comparisons`: what the hub knows of checks that fail with a landing's change, so that
//! the landing need not build `staging` to learn whether they fail there without it, and
//! which landing is comparing one now.

use serde::{Deserialize, Serialize};

use super::ResultKey;
use crate::config::Os;
use crate::ids::{CheckName, Commit, TicketId};
use crate::protocol::Outcome;

/// One request of the landing of `ticket` on a machine that runs `os`. A cloud session's ticket
/// is its token's, whatever the request says.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComparisonRequest {
    pub ticket: TicketId,
    pub os: Os,
    pub step: ComparisonStep,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "step", rename_all = "snake_case")]
pub enum ComparisonStep {
    /// Asks what is known of `checks`.
    Look { checks: Vec<CheckName> },
    /// Asks to be the one landing that compares `checks` at the `staging` commit `commit`. The
    /// reply lists those that no other landing is comparing, or has compared, there.
    Begin {
        commit: Commit,
        checks: Vec<CheckName>,
    },
    /// Ends the comparison of `checks` at `commit`. One with no verdict was not answered, and
    /// another landing may begin it.
    End {
        commit: Commit,
        checks: Vec<CheckName>,
        verdicts: Vec<ComparedCheck>,
    },
}

/// What a check did on a `staging` commit, without any landing's change: a pass or a confirmed
/// failure.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComparedCheck {
    pub check: CheckName,
    pub outcome: Outcome,
    /// The result key of a failure.
    pub failed_key: Option<ResultKey>,
    pub platform: Option<Os>,
    /// The paths the check reads. The verdict holds at any commit where none of them differs.
    pub inputs: Vec<String>,
    pub output: String,
}

/// The answer to a [`ComparisonRequest`], with one row per check the reply is about.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComparisonReply {
    pub checks: Vec<KnownCheck>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnownCheck {
    pub check: CheckName,
    /// The check's open regression.
    pub regression: Option<KnownRegression>,
    /// The comparisons that landings on machines of the same kind and operating system made in
    /// the last day or are making now, newest first.
    pub runs: Vec<ComparisonRun>,
}

/// An open regression, and what tells whether it still holds at a `staging` commit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnownRegression {
    pub ticket: TicketId,
    /// A commit where the check fails.
    pub fails_at: Commit,
    /// Every commit the ticket has landed. One landed after `fails_at` may have fixed the check
    /// although the ticket is still open for others.
    pub repairs: Vec<Commit>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComparisonRun {
    pub commit: Commit,
    /// The ticket whose landing compares or compared the check.
    pub ticket: TicketId,
    /// `None` while the comparison runs.
    pub verdict: Option<ComparedCheck>,
}
