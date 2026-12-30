//! `POST /comparisons`: what the hub knows of checks that fail with a landing's change, so that
//! the landing need not build `staging` to learn whether they fail there without it, and
//! which landing is comparing one now.

use serde::{Deserialize, Serialize};

use super::ResultKey;
use crate::config::Os;
use crate::ids::{CheckName, Commit, InputHash, TicketId};
use crate::protocol::Outcome;
use crate::time::Timestamp;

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
    /// Records that the landing is refused for `checks` because they passed on `staging` before,
    /// without a comparison. The reply lists them. The ticket's next landing compares them.
    Refuse { checks: Vec<CheckName> },
}

/// What a check did on a `staging` commit, without any landing's change: a pass or a confirmed
/// failure.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComparedCheck {
    /// The express command and settings that led to this base comparison.
    /// Older workers and ordinary gates provide no express evidence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub express: Option<String>,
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
    /// Where the check passed in the last day, newest first: in a tip round, a train, the gate
    /// of a change that landed, or a landing's comparison.
    #[serde(default)]
    pub passes: Vec<StagingPass>,
    /// Every commit landed by the ticket of the check's last regression, open or not.
    #[serde(default)]
    pub repairs: Vec<Commit>,
    /// The runs of the last day that fleet machines made to verify a failure of the check on
    /// `staging`, newest first. They are not among `passes`: a failure that only containers see
    /// says nothing against a change.
    #[serde(default)]
    pub verified: Vec<VerifiedRun>,
    /// The check has an open regression, or was seen failing on `staging` in the last two hours,
    /// so `passes` do not say that a change is at fault.
    #[serde(default)]
    pub disputed: bool,
    /// The ticket's last landing was refused for this check without a comparison.
    #[serde(default)]
    pub refused: bool,
}

/// A fleet machine's run of a check for a request to verify its failure on `staging`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifiedRun {
    pub commit: Commit,
    pub hash: InputHash,
    pub outcome: Outcome,
}

/// A pass of a check on `staging`. For a gate, `commit` is the one its change landed as.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagingPass {
    pub commit: Commit,
    pub at: Timestamp,
    /// The base of a gate whose change was replayed onto a newer tip when it landed. The gate saw
    /// nothing of the commits between.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gated_base: Option<Commit>,
}

impl StagingPass {
    /// The newest `staging` commit whose content the run read.
    pub fn ran_on(&self) -> &Commit {
        self.gated_base.as_ref().unwrap_or(&self.commit)
    }
}

/// An open regression, and what tells whether it still holds at a `staging` commit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnownRegression {
    pub ticket: TicketId,
    /// The first commit where the check is known to fail.
    pub fails_at: Commit,
    /// The commits of the last day where fleet machines saw the check fail on `staging`. Unlike
    /// `fails_at`, one of these may hold what the ticket has landed, which then did not fix the
    /// check. A cloud container's own failures are left out, because the fleet has to confirm
    /// them.
    #[serde(default)]
    pub failures: Vec<Commit>,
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
    /// A fleet machine has seen a cloud session's failure on the same inputs, in a tip round or
    /// in a landing's comparison. The hub then files a repair only for a failure at the tip, so
    /// this verdict answers only at commits where the check's inputs are the same. Always false
    /// for a fleet machine's own comparison.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub superseded: bool,
}
