//! Check results, statistics and state on the hub's wire.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::{Outcome, ResultCost};
use crate::config::Os;
use crate::ids::{CheckName, Commit, InputHash, MachineId, RecordId, TicketId};
use crate::time::Timestamp;

/// How many lines of a failure's output [`NewResult::tail`] keeps.
pub const OUTPUT_TAIL_LINES: usize = 40;

/// The most bytes [`NewResult::tail`] keeps, so that one check printing very long lines cannot
/// make the hub store megabytes per failure.
pub const OUTPUT_TAIL_BYTES: usize = 16 * 1024;

/// The last [`OUTPUT_TAIL_LINES`] lines of `text`, cut to at most [`OUTPUT_TAIL_BYTES`] bytes
/// from the end, or `None` when `text` holds nothing but whitespace.
#[must_use]
pub fn output_tail(text: &str) -> Option<String> {
    if text.trim().is_empty() {
        return None;
    }
    let lines: Vec<&str> = text.lines().collect();
    let kept = lines[lines.len().saturating_sub(OUTPUT_TAIL_LINES)..].join("\n");
    if kept.len() <= OUTPUT_TAIL_BYTES {
        return Some(kept);
    }
    let mut start = kept.len() - OUTPUT_TAIL_BYTES;
    while !kept.is_char_boundary(start) {
        start += 1;
    }
    Some(kept[start..].to_owned())
}

/// A result cache key. `platform` is `None` for a check with `platforms = "any"`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ResultKey {
    pub check: CheckName,
    pub hash: InputHash,
    pub platform: Option<Os>,
}

/// A gate with no commits to push reports the exact checks it passed on staging.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RegressionRestore {
    pub ticket: TicketId,
    pub session: crate::ids::SessionId,
    pub staging: Commit,
    pub passes: Vec<ResultKey>,
}

/// The checks a failed tip still fails and the commits it verified.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TipFailure {
    pub checks: Vec<ResultKey>,
    /// Commits in this tip that were outside the verified branch when the round began.
    pub unverified_commits: Vec<Commit>,
}

/// Failures observed while running required checks at one tip candidate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TipCheckFailures {
    pub commit: Commit,
    pub checks: Vec<ResultKey>,
}

/// A recorded tip failure with a passing gate result on the ticket that repaired it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegressionRepair {
    pub failed: ResultKey,
    pub first_bad: Commit,
    pub landing: Commit,
    /// The base where the repair passed if it was replayed over newer landings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gated_base: Option<Commit>,
}

/// A cached outcome.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachedResult {
    pub key: ResultKey,
    pub outcome: Outcome,
    pub machine: MachineId,
    pub record: RecordId,
    pub at: Timestamp,
    /// Where the saved output is, for a failure.
    pub output: Option<String>,
    /// The last lines of the failure's output, so another machine can quote it without reading the
    /// failing machine's disk.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tail: Option<String>,
}

/// `POST /results/lookup`; the reply holds one entry per key, in order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LookupRequest {
    pub keys: Vec<ResultKey>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LookupReply {
    pub results: Vec<Option<CachedResult>>,
}

/// Where a check run happened: in which kind of run the daemon stored its result. The hub
/// counts runs per check, day and stage (`check_run_days`), so it can say whether a check
/// guards the landing gate, holds `master` in a tip round, runs only after `master` moves, or
/// runs only when an agent asks for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RunStage {
    /// The gate `ignite land` runs.
    Gate,
    /// A tip round, before `master` moves: the checks that must pass for it to move, and the
    /// culprit searches the round waits for.
    TipBefore,
    /// A tip round, after `master` moved: the checks past the round's budget.
    TipAfter,
    /// An agent's own `ignite test` or `ignite check`, or the prebuild of its tree.
    Agent,
    /// Anything else: batch work, idle audits, historical attribution.
    Other,
}

impl RunStage {
    /// Strictest first: a check that ran in several stages in a window counts under the first.
    pub const ALL: [RunStage; 5] = [
        RunStage::Gate,
        RunStage::TipBefore,
        RunStage::TipAfter,
        RunStage::Agent,
        RunStage::Other,
    ];

    /// The name stored by the hub and sent on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            RunStage::Gate => "gate",
            RunStage::TipBefore => "tipbefore",
            RunStage::TipAfter => "tipafter",
            RunStage::Agent => "agent",
            RunStage::Other => "other",
        }
    }
}

/// One result to store.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewResult {
    pub key: ResultKey,
    pub outcome: Outcome,
    pub machine: MachineId,
    pub record: RecordId,
    pub output: Option<String>,
    /// The last [`OUTPUT_TAIL_LINES`] lines of a failure's output. `output` is a path on the
    /// machine that ran the check, so without this a failure stored by one machine could not
    /// be read from any other. `None` for a pass, or from a daemon built before it was sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tail: Option<String>,
    /// What the check cost on this run. The hub adds it to the check's cost history, so scores
    /// follow live runs and not only the imported history.
    #[serde(default)]
    pub cost: ResultCost,
    /// The areas of the change the check ran on (see `score`). The hub counts a stored pass or
    /// failure as one run, and a failure as one failure, in each of them, so a check's failure
    /// rate per area follows live runs. Empty for a run at the tip, which is no one change.
    #[serde(default)]
    pub areas: Vec<String>,
    /// Where the check ran. `None` from a daemon built before it was sent; the hub stores
    /// that as `unknown`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<RunStage>,
}

/// `POST /results/store`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoreRequest {
    pub results: Vec<NewResult>,
    /// The areas of the change the checks ran on (see `score`). Each stored pass or failure is
    /// counted as one run, and a failure as one failure, in each of these areas.
    #[serde(default)]
    pub areas: Vec<String>,
}

/// `POST /flaky`: a check failed, then passed at once on the same inputs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlakyReport {
    pub check: CheckName,
    pub hash: InputHash,
    pub commit: Commit,
    pub machine: MachineId,
    /// The check's family is in the always set, so the check is never switched off.
    #[serde(default)]
    pub always: bool,
    /// Names the command run in which the check failed, the same for every check that failed
    /// in that run; empty when unknown. The hub uses it to tell one fault of the machine, which
    /// makes many checks flake at once, from flaky checks.
    #[serde(default)]
    pub command: String,
    /// An excerpt from the failed run, including the check's own output when available.
    #[serde(default)]
    pub output: String,
    /// The failed try was ended by a signal or a cancellation, not by the check failing, so the
    /// record says nothing about the check. The hub keeps it but counts it toward nothing.
    #[serde(default)]
    pub interrupted: bool,
    /// How many checks failed on the first try of the command, whether or not they passed on
    /// retry. When many fail at once the cause is the machine or the build, not the checks.
    #[serde(default)]
    pub failed_in_command: u32,
    /// The ticket whose tree ran the command, when a worker's own command or the ticket's
    /// landing gate ran it. Such a flake may be of a test only that tree has, or of inputs
    /// no commit holds, so the hub reports it to this ticket rather than filing it for the
    /// check's family. `None` for tip verification and other runs of shared commits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket: Option<TicketId>,
}

/// A saved flake returned by `GET /checks/flaky/evidence` for its filing ticket.
/// Older imports may have a tree hash instead of an input hash, or lack a hash entirely.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlakyEvidence {
    pub check: String,
    pub hash: String,
    pub commit: String,
    pub machine: String,
    pub at: Timestamp,
    pub always: bool,
    pub command: String,
    pub output: String,
    #[serde(default)]
    pub interrupted: bool,
    #[serde(default)]
    pub failed_in_command: u32,
    /// The ticket whose tree ran the command (see [`FlakyReport::ticket`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,
}

/// What the files in a check's fix changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FixOutcome {
    Product,
    TestOnly,
    /// Only shared test-harness code (`repository.harness_paths`) changed, possibly with test
    /// files. It is neither a product catch nor evidence that the check is invalid.
    Harness,
    None,
}

impl FixOutcome {
    /// An empty file list means no change. A single product path whose diff was not test-only
    /// makes the fix a product fix. Otherwise a fix that touched any file in `harness_files`
    /// (the landed files matching `repository.harness_paths`, chosen by the daemon) is a
    /// harness fix, and one that touched only test files is a test-only fix.
    pub fn classify(
        files: &[String],
        test_paths: &[String],
        harness_files: &[String],
        test_only_files: &[String],
    ) -> Self {
        if files.is_empty() {
            Self::None
        } else if !files.iter().all(|file| {
            test_paths
                .iter()
                .any(|pattern| crate::inputs::path_matches(pattern, file))
                || harness_files.iter().any(|path| path == file)
                || test_only_files.iter().any(|path| path == file)
        }) {
            Self::Product
        } else if files.iter().any(|file| harness_files.contains(file)) {
            Self::Harness
        } else {
            Self::TestOnly
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Product => "product",
            Self::TestOnly => "test-only",
            Self::Harness => "harness",
            Self::None => "none",
        }
    }
}

/// Where the failure was observed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FixSource {
    Regression,
    Flaky,
    Gate,
}

impl FixSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Regression => "regression",
            Self::Flaky => "flaky",
            Self::Gate => "gate",
        }
    }
}

/// One check's outcome when the ticket that held it closed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckFix {
    pub check: CheckName,
    pub ticket: TicketId,
    pub at: Timestamp,
    pub outcome: FixOutcome,
    pub source: FixSource,
    /// The first bad commit when the ticket closed, for a regression.
    pub first_bad: Option<Commit>,
    /// The last commit of the fix that landed, if one was recorded.
    pub fixing_commit: Option<Commit>,
}

/// Whether a check is run and cached.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckState {
    On,
    Off,
    /// Runs, but its results are not reused, after an audit disagreed with the cache.
    Uncached,
}

/// Runs and failures of a check after changes to one area.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AreaStats {
    pub area: String,
    pub runs: u32,
    pub failures: u32,
}

/// One check's record, in `GET /checks/stats?family=`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CheckStats {
    pub check: CheckName,
    pub family: Arc<str>,
    pub state: CheckState,
    pub areas: Vec<AreaStats>,
    /// The median of the last 20 costs.
    pub median_cost: Option<f64>,
    /// `instructions` (billions) or `cpu_s`.
    pub unit: Arc<str>,
    /// When the newest result of this check at any input hash was stored, on the platform the
    /// request named with `platform=` (empty for portable checks). Read from the result cache
    /// when asked, never from the record frozen at the day's start, so it is current. `None`
    /// when the request named no platform or the cache holds no result for it. Tip
    /// verification runs a check past the budget whose newest result is old (see
    /// `ignite_core::tipround::STALE_S`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_result: Option<Timestamp>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CheckStatsReply {
    pub family: String,
    /// The family's failure rate over all its runs.
    pub family_rate: f64,
    /// Run counts across all areas, even when the response includes only selected areas.
    /// Absent on hubs that report only the original, unclassified failure rates.
    #[serde(default)]
    pub runs: Option<u64>,
    pub checks: Vec<CheckStats>,
    /// What starting one of the family's commands costs, in billions of instructions and in CPU
    /// seconds, estimated from its recent runs (`score::startup`); `None` while unknown. The
    /// checks' costs leave it out, so the gate charges it once for each family it runs.
    #[serde(default)]
    pub startup_billions: Option<f64>,
    #[serde(default)]
    pub startup_cpu_s: Option<f64>,
}

impl CheckStatsReply {
    /// Keeps the family's name and each unit once, instead of once for each check. A family can
    /// have hundreds of thousands of checks.
    pub fn share_texts(&mut self) {
        let mut shared: Vec<Arc<str>> = Vec::new();
        for check in &mut self.checks {
            for text in [&mut check.family, &mut check.unit] {
                if let Some(found) = shared.iter().find(|found| *found == text) {
                    *text = Arc::clone(found);
                } else {
                    shared.push(Arc::clone(text));
                }
            }
        }
    }
}

/// The most history rows on a page with area counts or newest results.
pub const CHECK_STATS_PAGE_SIZE: usize = 8192;

/// Gates that rank by family share need only states and costs. Request up to 32,768
/// of these smaller rows together to save round trips. The hub still shortens a page
/// whose serialized response would exceed the byte limit.
pub const CHECK_COST_PAGE_SIZE: usize = 4 * CHECK_STATS_PAGE_SIZE;

/// A paged history reply. Only the first page has the family's `runs` and `family_rate`: a later
/// one has no `runs` and a rate of zero. Older hubs ignore the page parameters and return the
/// full history without a cursor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CheckStatsPage {
    #[serde(flatten)]
    pub reply: CheckStatsReply,
    /// Pass this check name as `after` to request the next page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_after: Option<CheckName>,
}

/// The reply to `GET /checks/stats?check=<name>`, with `check` given once for each name: whether
/// each named check is switched on. A name the hub does not know is left out. It reads one row
/// for each name, where the family's record can be hundreds of thousands of rows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckStates {
    pub states: BTreeMap<CheckName, CheckState>,
}

/// `POST /checks/state`: switches a check on or off by hand (`ignite flaky on|off`). The hub
/// records who did it, and comments on the check's flaky ticket if it has one. A check switched
/// off gets an owner in the same request: `ticket` when it names one, else its family's triage
/// ticket, unless an open ticket already owns it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckStateChange {
    pub check: CheckName,
    /// `on` or `off`; `uncached` is refused, because only an audit sets it.
    pub state: CheckState,
    /// Why, in the words of whoever switched it.
    #[serde(default)]
    pub note: String,
    /// The ticket, an ID or alias, that owns a check switched off: it holds the check until a
    /// landing switches it back on or retires it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckStateChanged {
    pub check: CheckName,
    pub previous: CheckState,
    pub state: CheckState,
    /// The flaky ticket the change was recorded on, if the check has one.
    pub ticket: Option<String>,
    /// The open ticket that owns the check once it is switched off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
}

/// `POST /checks/drop-renamed`: drops the hub's rows for checks whose names contain `from` and
/// that have a counterpart named with `to` in place of the first `from` (`ignite flaky
/// drop-renamed`). Each ticket holding one is also updated to stop naming it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenamedDrop {
    pub from: String,
    pub to: String,
}

/// What `POST /checks/drop-renamed` dropped.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenamedDropped {
    /// The old check names whose rows were dropped, in order.
    pub checks: Vec<String>,
    /// The tickets that stopped naming one of them.
    pub tickets: Vec<String>,
}

/// One switch of a check's state by hand.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandSwitch {
    pub state: CheckState,
    pub actor: String,
    pub machine: String,
    pub at: Timestamp,
    pub note: String,
}

/// One check in `GET /checks/flaky`: a check that is switched off, has flaked or was switched
/// by hand.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlakyCheck {
    pub check: CheckName,
    pub family: String,
    pub state: CheckState,
    /// Flaky records of the check, not counting those from a command in which many checks
    /// flaked at once (a fault of the machine).
    pub flaky_records: u32,
    pub last_flaky: Option<Timestamp>,
    /// The newest ticket filed for the check's flaky records.
    pub ticket: Option<String>,
    /// The last time someone switched it by hand.
    pub switched: Option<HandSwitch>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlakyChecksReply {
    pub checks: Vec<FlakyCheck>,
    /// The switched-off checks that no open ticket owns. Upkeep puts each on its family's
    /// triage ticket on its next pass, and files an alert if any is still unowned an hour later.
    #[serde(default)]
    pub unowned: Vec<String>,
}

/// `POST /regressions/move`: moves one check's regression onto another ticket. `ticket` is an
/// ID or alias, which the hub resolves.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegressionMove {
    pub check: CheckName,
    pub ticket: String,
}

/// The reply to [`RegressionMove`]: the ticket the check was on and the one it is on now, which
/// are equal when it was already there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegressionMoved {
    pub check: CheckName,
    pub from: TicketId,
    pub to: TicketId,
}

/// `POST /regressions/retire`: explicitly retires a deleted check's regression after a
/// successful authoritative listing at the latest verified tip confirmed its removal, or, when
/// `listed_at` is set, after a landing's own listing did.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegressionRetire {
    pub check: CheckName,
    /// Why the check was intentionally removed.
    pub note: String,
    /// The commit at which a landing's gate listed the check's family and found the check
    /// absent. The hub then takes that listing as the evidence, as it does for a landing that
    /// pushes commits, so the check stays switched off until a verified tip that follows
    /// confirms the deletion. `None` asks for the latest verified tip's listing instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listed_at: Option<Commit>,
}

/// The reply to [`RegressionRetire`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegressionRetired {
    pub check: CheckName,
    pub ticket: TicketId,
    pub commit: Commit,
    #[serde(default)]
    pub already_retired: bool,
}

/// `POST /tips/unclaimed`: which of one family's checks at a tip still need a run, asked by a
/// tip round before it builds and lists the family. A slow machine used to build a family and
/// then find that faster machines had claimed every batch meanwhile.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TipUnclaimed {
    pub commit: Commit,
    /// The family's name in claims, with the scope the round claims its batches under:
    /// `<family>`, `<family>@<os>` or `<family>@<os>@<machine>`.
    pub family: String,
    /// The machine asking. Its own claims do not hold a batch against it.
    pub machine: MachineId,
    pub batches: Vec<TipUnclaimedBatch>,
}

/// One batch of [`TipUnclaimed`]: its number, as every machine cuts it, and the result keys of
/// the checks in it that the asking machine still has to run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TipUnclaimedBatch {
    pub batch: u32,
    pub checks: Vec<ResultKey>,
}

/// The checks of a [`TipUnclaimed`] whose batch no other machine holds an unexpired claim on
/// and whose key has no stored result.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TipUnclaimedReply {
    pub checks: Vec<CheckName>,
}

/// A family's stored listing is found by the family's name and its listing hash, the hash of
/// everything the family's `list` command can read.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ListingKey {
    pub family: String,
    pub hash: InputHash,
}

/// `POST /listings/lookup`; the reply holds one entry per key, in order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListingLookup {
    pub keys: Vec<ListingKey>,
    /// Return an empty string for each stored listing when the caller only needs to know it exists.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub presence_only: bool,
    /// With `presence_only`, return each stored text's digest when available.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub digests: bool,
    /// The reader accepts the reply as a zstd frame. A hub from before this field ignores it and
    /// sends plain JSON, so a reader tells the two apart by the frame's first bytes.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub zstd: bool,
}

/// The stored listing of each key asked for, or `None` where the hub has none. A listing is
/// text the daemon wrote; the hub keeps it without reading it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListingReply {
    pub listings: Vec<Option<String>>,
}

/// `POST /listings/store`: a listing one machine made, for every machine to reuse while the
/// family's listing hash holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredListing {
    pub key: ListingKey,
    pub listing: String,
}
