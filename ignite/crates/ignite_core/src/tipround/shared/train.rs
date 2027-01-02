//! The wire and storage records for a release train. A cut fixes membership.
//! Repairs change the head and generation, invalidating earlier claims and verdicts.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::config::Os;
use crate::ids::{CheckName, Commit, InputHash, MachineId, TicketId};
use crate::protocol::hub::ResultKey;
use crate::time::Timestamp;

mod budget;
mod join;
mod owed;
pub mod partial;
pub mod portable;
pub mod recheck;
mod report;
pub mod upload;
pub use budget::Budget;
pub use join::{JoinStep, JoinStepEntry};
pub use owed::{OwedAdaptation, OwedState};
pub use recheck::{Recheck, reruns};
pub use report::{
    BranchDecision, FamilyVerdictAge, HubLag, MissingEvidence, PlatformProgress, Report,
    VERDICT_BOUND_HOURS, VerdictAges,
};

/// Advertise support even while cuts are disabled. An absent version identifies
/// a writer that cannot distinguish a train from an ordinary candidate.
pub const VERSION: u16 = 1;

/// Metadata identifying the original repair for a staging adaptation.
pub const ADAPTATION_KEY: &str = "train_adaptation";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub reference: String,
    pub interval_hours: u32,
    pub defer_after_minutes: u32,
    /// `[train] switch_off_unattributed`. Absent from an older daemon's policy, which keeps
    /// such a failure holding the train.
    #[serde(default)]
    pub switch_off_unattributed: bool,
    /// `[train] repair_after_verdicts`. Absent from an older daemon's policy, which keeps
    /// repairing from the first failure.
    #[serde(default)]
    pub repair_after_verdicts: bool,
    /// `[train] repair_silent_minutes`: how long the machine that holds a repair may go without
    /// a heartbeat before the hub gives the repair to another. Zero, and absent from an older
    /// daemon's policy, waits as long as for any machine to count as offline.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub repair_silent_minutes: u32,
    /// `[train] deadline_minutes`: the minutes from the cut after which the train ships what it
    /// has proved (see [`Settings::past_deadline`]). Zero, and absent from an older daemon's
    /// policy, sets no deadline.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub deadline_minutes: u32,
    /// `[train] helpers`: the machines besides the canonical hosts that may take portable
    /// batches. Absent from an older daemon's policy, which leaves each portable family to its
    /// one owner.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub helpers: Vec<String>,
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes a reference"
)]
fn is_zero(minutes: &u32) -> bool {
    *minutes == 0
}

impl Settings {
    /// When the train cut at `record.started_at` should have promoted, or `None` with no
    /// deadline.
    #[must_use]
    pub fn deadline(&self, record: &Record) -> Option<Timestamp> {
        deadline(record, self.deadline_minutes)
    }

    /// Whether the train is past its deadline at `now`. Past it, the train ships what it has
    /// proved: selection forces only the mandatory checks, repairs start at the first failure,
    /// unattributed failures without a product catch are switched off at once, and repairs that
    /// would invalidate most cached verdicts are refused.
    #[must_use]
    pub fn past_deadline(&self, record: &Record, now: Timestamp) -> bool {
        self.deadline(record).is_some_and(|at| now >= at)
    }
}

/// The deadline `minutes` after `record`'s cut, or `None` for zero minutes.
#[must_use]
pub fn deadline(record: &Record, minutes: u32) -> Option<Timestamp> {
    (minutes > 0).then(|| record.started_at.plus_seconds(f64::from(minutes) * 60.0))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct TrainId(pub u64);

/// The same commit can occur in more than one cut.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pin {
    pub train: TrainId,
    pub generation: u64,
    pub head: Commit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Preparing,
    Verifying,
    Repairing,
    Promoting,
    Reconciling,
    Complete,
}

/// The hub keeps the original cutoff even after it has to repair the cut.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub pin: Pin,
    pub expected_master: Commit,
    pub cutoff: Timestamp,
    pub cut: Commit,
    pub started_at: Timestamp,
    pub phase: Phase,
    pub blocked: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub verification_blocks: BTreeMap<Os, VerificationBlock>,
    /// A source build can prevent the rest of the inventory from running.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub broken_build: Option<ResultKey>,
    pub first_failure_at: Option<Timestamp>,
    pub defer_at: Option<Timestamp>,
    pub escalate_at: Timestamp,
    /// An earlier train's exclusion cannot be applied at this head, because later work changed
    /// the same lines, or because a check that passes at the head fails without the landing.
    /// Retrying at the same head cannot succeed, so the hub hands out no exclusion of this source
    /// until the head changes or its owner nominates a replacement ([`Remedy::Nominate`]). An older hub leaves it out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exclusion_conflict: Option<ExclusionConflict>,
    /// The adaptations of earlier trains' repairs that had not landed on `staging` in time for
    /// this cut (see [`OwedAdaptation`]). An older hub leaves it out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub owed: Vec<OwedAdaptation>,
    /// This train completed without shipping (for example, because a landing that held it on
    /// an exclusion conflict was repaired on `staging` outside its cut), so the next train cuts
    /// from the same `expected_master`. An older hub leaves it out.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub retired: bool,
}

/// An exclusion that cannot be applied at a head, and the ticket that owns its repair.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExclusionConflict {
    /// The receipt of the earlier train's deferred landing.
    pub source: Commit,
    /// The train head at which the exclusion could not be applied.
    pub head: Commit,
    /// The deferred landing's owner, told the ways to resolve it and offered
    /// like a train repair until then.
    pub owner: TicketId,
    pub reason: String,
    /// The landing's original failing checks, while the platforms run them again at `head`. The
    /// owner is told, and the train held, only once this is gone. An older hub leaves it out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recheck: Option<Recheck>,
}

impl ExclusionConflict {
    /// Whether the exclusion of `source` already conflicted at `head`.
    pub fn holds(&self, head: &Commit, source: &Commit) -> bool {
        self.head == *head && self.source == *source
    }
}

/// A verifier pauses after repeated conflicts while other platforms can continue.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerificationBlock {
    pub reason: String,
    pub retry_at: Timestamp,
}

/// The hub stores groups in integration order. A bundled landing can have several
/// tickets. The receipt identifies the last commit of the original landing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LandingGroup {
    pub receipt: Commit,
    pub accepted_at: Timestamp,
    pub commits: Vec<Commit>,
    /// Each ticket and its acceptance ID at the time of landing.
    pub tickets: Vec<(TicketId, Option<String>)>,
    pub dependents: Vec<Commit>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lease {
    pub pin: Pin,
    pub writer: MachineId,
    pub serial: u64,
    pub expires_at: Timestamp,
}

/// Operations on individual landings include the source receipt or repair SHA
/// in their identity. Retrying with a new lease preserves that identity.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    Cut,
    Verify(Os),
    /// Run the original failing checks of a deferred landing whose exclusion conflicted. A
    /// verifier claims it when the train's record says that its platform owes it.
    Recheck(Os),
    /// Attach attribution to a completed verifier's failing evidence.
    Attribute(Os),
    Repair(Commit),
    Propagate(Commit),
    RevertTrain(Commit),
    RevertStaging(Commit),
    Exclude(Commit),
    Promote,
    Reconcile,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EffectId {
    pub train: TrainId,
    pub generation: u64,
    pub operation: Operation,
}

/// The operation selects the configured destination ref. Its old value can
/// differ from the train head, or be absent when creating the ref.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mutation {
    pub lease: Lease,
    pub operation: Operation,
    pub expected_ref: Option<Commit>,
    pub target: Commit,
}

impl Mutation {
    pub fn id(&self) -> EffectId {
        EffectId {
            train: self.lease.pin.train,
            generation: self.lease.pin.generation,
            operation: self.operation.clone(),
        }
    }
}

/// A repair is authorized by its in-progress ticket. Keep the entire gated
/// range so recovery and propagation use the same commits after a restart.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Append {
    pub reference: String,
    pub target: crate::protocol::hub::TrainRepairTarget,
    pub ticket: TicketId,
    pub session: crate::ids::SessionId,
    pub tree: crate::ids::TreeId,
    pub work: crate::protocol::tickets::LandedWork,
    /// The check families whose inputs the repair's changed files touch, as its landing gate
    /// scoped them. Past the train's deadline the hub refuses a repair whose families hold more
    /// than a quarter of the generation's verdicts, since each of those runs again. `None` from
    /// an older daemon, whose repair is never refused for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub touched_families: Option<BTreeSet<String>>,
}

/// A journal entry without an observation needs a remote read before recovery.
/// A successful read can itself find that the ref is absent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Effect {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repair: Option<Box<Append>>,
    /// A single undo can remove several dependent landing groups.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removed_groups: Vec<Commit>,
    /// Earlier staging tips that advanced without the gated patch. Each
    /// observation fences the previous push before a fresh gate can replace it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub races: Vec<(Mutation, Observation)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub displaced_catches: Vec<crate::ids::CheckName>,
    pub intent: Mutation,
    pub intended_at: Timestamp,
    pub observed: Option<Observation>,
    pub finalized_at: Option<Timestamp>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Observation {
    pub at: Timestamp,
    pub remote: Option<Commit>,
}

/// The verifier reports one attempt, even when it could not claim a lease.
/// A completed round can have failed checks. Only a round that returned an error sets `error`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundOutcome {
    pub pin: Pin,
    pub platform: Os,
    pub started_at: Timestamp,
    pub ended_at: Timestamp,
    pub ran: u32,
    pub cached: u32,
    pub verdicts: usize,
    pub error: Option<String>,
    /// What a round that ended without every verdict still waits for, by family.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting: Option<String>,
}

/// An operator's remedy for a train that cannot make progress by itself. Each one replaces a
/// hand edit to the hub's database and leaves a [`RemedyEntry`] in the train's journal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Remedy {
    /// The platform's verifier lists the head again on its next round. Its recorded
    /// obligations shrink to the keys that have a verdict, so the new listing replaces them,
    /// and every verdict for a key that is still required is kept.
    Relist(Os),
    /// Start the next generation on the same head, so every platform's evidence restarts.
    /// Passes already stored for the same inputs come back through result lookups.
    Recut,
    /// During reconciliation, name the staging landing that delivered repair `source`
    /// for closed adaptation `owner`. The verifier must see it in staging history.
    /// During verification, name a landing in this cut that fixed the deferred landing
    /// `source` for its current `owner`. The exclusion lifts only once every canonical
    /// verifier passes the original failing checks again at this head.
    Nominate {
        source: Commit,
        receipt: Commit,
        owner: TicketId,
    },
    /// Not an operator's: the hub writes this entry itself, and refuses it as a request. The
    /// exclusion of the deferred landing `source` conflicted at the pin's head, and its original
    /// failing checks passed there with the results `passed`. The entry names no landing as the
    /// fix, because finding it would take a search.
    Rechecked {
        source: Commit,
        passed: Vec<ResultKey>,
    },
}

/// One remedy in the train's journal: who asked for it, why, and the pin it applied to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemedyEntry {
    pub remedy: Remedy,
    pub pin: Pin,
    pub machine: MachineId,
    pub reason: String,
    pub at: Timestamp,
}

/// One new generation in the train's journal: the pin it started and why. The hub writes one
/// for every generation after the cut, whatever started it, so that a train that verifies the
/// same head twice always says why (release train 7 restarted its verification on an unchanged
/// head after 1 hour 27 minutes, and nothing recorded the cause).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GenerationEntry {
    pub pin: Pin,
    pub cause: String,
    pub at: Timestamp,
}

/// The end of a failed listing's output and whether the command failed twice alike.
/// Only a repeated failure stops discovery of the family for the rest of this pin.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListingFailure {
    pub output: String,
    pub repeated: bool,
}

/// Exact obligations and progress for one canonical host. An incomplete
/// listing cannot prove that every required check passed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evidence {
    pub pin: Pin,
    pub platform: Os,
    pub policy_hash: InputHash,
    pub listing_complete: bool,
    pub required: Vec<ResultKey>,
    pub passed: Vec<ResultKey>,
    /// Confirmed check failures. Infrastructure faults leave the check without a verdict.
    pub failed: Vec<ResultKey>,
    /// Witnesses the hub required that the family's complete listing on this verifier no
    /// longer names, because a later commit in the train renamed or deleted the check. They
    /// were dropped from the obligation rather than waited for. Also the witnesses of families
    /// that run only after `master` moves, whose keys are in `deferred`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dropped_witnesses: Vec<CheckName>,
    /// Listed keys that are not obligations: past the `[train] verify_minutes` budget and not
    /// forced. They never hold the train, and run after `master` moves. Disjoint from
    /// `required`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deferred: Vec<ResultKey>,
    /// Required keys without a verdict whose last run on this verifier ended incomplete after
    /// its retries: the command reported nothing for them, hung, could not run, or a build they
    /// need failed. On December 16 a train's own harness did not compile, and its 12,527 oracle
    /// checks for one engine stayed like this in every generation. They count as answered when the hub decides
    /// whether a generation may be repaired, so that a repair can fix the train's own cause.
    /// They never count as passed. Each is also in `required` and in neither verdict list.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub incomplete: Vec<ResultKey>,
    /// Families whose listing failed on this verifier (`<family>:listing` or an unkeyable check),
    /// when every other family listed. Like `incomplete`, they never allow promotion
    /// (`listing_complete` stays `false`), but once every required check is answered the
    /// generation has nothing left to discover without a repair, so the hub treats the platform
    /// as answered and accepts a repair of the train's own copy.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub failed_listings: Vec<CheckName>,
    /// Local failures can join the repair even while another listing is still pending.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub listing_failures: BTreeMap<CheckName, ListingFailure>,
}

impl Evidence {
    /// Removes every key `drop` names from each of the evidence's lists.
    pub fn forget(&mut self, drop: impl Fn(&ResultKey) -> bool) {
        for keys in [
            &mut self.required,
            &mut self.passed,
            &mut self.failed,
            &mut self.deferred,
            &mut self.incomplete,
        ] {
            keys.retain(|k| !drop(k));
        }
    }
}

/// One host's [`Evidence`] reduced to its counts and failures, for `ignite train show`. The
/// full lists name every check of a generation, over 300,000 keys on macOS, which made the
/// show reply larger than the 64 MB the CLI reads.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceCount {
    pub pin: Pin,
    pub platform: Os,
    pub listing_complete: bool,
    pub required: usize,
    pub passed: usize,
    pub failed: Vec<ResultKey>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BranchDisposition {
    Pending,
    Retained,
    Removed(Commit),
    Applied(Commit),
    Equivalent(Commit),
    Adaptation(TicketId),
    IntentionalDifference(String),
}

/// A deferred landing retains its original receipt across later cuts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Disposition {
    pub pin: Pin,
    pub source: Commit,
    pub train: BranchDisposition,
    pub staging: BranchDisposition,
    pub owner: TicketId,
    pub evidence: Vec<ResultKey>,
    pub verified_replacement: Option<Commit>,
}

/// Disabling cuts may leave a promotion or a reconciliation to finish.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rollback {
    Draining,
    Blocked(String),
    Safe,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Status {
    pub active: Option<Record>,
    pub pending_boundary: Option<Timestamp>,
    pub rollback: Option<Rollback>,
}

/// Only a train-aware writer sends this envelope. The hub checks the version
/// before interpreting the request or granting a lease.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Request {
    pub version: u16,
    pub action: Action,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    /// A diagnostic only. Older hubs reject this unknown variant without executing a command.
    Round(RoundOutcome),
    Poll {
        platform: Os,
        master: Commit,
        staging: Commit,
        history: Vec<Commit>,
        remote: Option<Commit>,
    },
    /// Master includes a train repair which staging has yet to merge. An
    /// older hub must reject this snapshot instead of using it for a cut.
    Diverged {
        master: Commit,
        staging: Commit,
        history: Vec<Commit>,
    },
    Claim {
        pin: Pin,
        operation: Operation,
    },
    /// Extend a live operation without restarting the verifier attempt.
    Renew(Lease),
    /// Ask whether a lease is still live on the train's current generation, without extending
    /// it. Changes nothing. The reply's `status` carries the active train, and its `lease` echoes
    /// the lease only while the hub still honors it. An older hub rejects this unknown variant,
    /// which the verifier treats like an unreachable hub.
    Held(Lease),
    Batch {
        lease: Lease,
        claim: crate::protocol::hub::TipClaim,
    },
    /// Renew the first claim and request the next batch without declaring the first done.
    /// An older hub rejects this action, so the verifier keeps running one batch at a time.
    BatchPair {
        lease: Lease,
        claim: crate::protocol::hub::TipClaim,
        next: u32,
    },
    /// Reuse the shared verifier's commands under an exact train pin.
    Verify {
        lease: Lease,
        request: Box<super::Command>,
    },
    Evidence {
        lease: Lease,
        evidence: Evidence,
        /// The verifier listed the same head again and its obligations changed, such as when a
        /// check was switched off or a deployed Ignite listed a family differently. The report
        /// replaces the earlier obligations instead of adding to them. An older hub ignores the
        /// field and refuses the report, as it did before.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        relisted: bool,
    },
    /// One part of an [`Action::Evidence`] too large to send whole (see [`upload`]). The hub
    /// stores the part and answers with the parts it holds. Once it holds every part, it
    /// handles the joined evidence as it handles [`Action::Evidence`]. An older hub rejects this
    /// unknown variant, and the verifier then sends the evidence whole.
    EvidencePart {
        lease: Lease,
        part: upload::Part,
    },
    BrokenBuild {
        lease: Lease,
        evidence: Evidence,
        build: ResultKey,
        /// As in [`Action::Evidence`]: the report replaces the earlier obligations.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        relisted: bool,
    },
    VerificationBlocked {
        lease: Lease,
        reason: String,
    },
    /// Commit the exact recovery set and proof together with the push intent.
    Defer {
        mutation: Mutation,
        sources: Vec<Commit>,
        result: ResultKey,
        owner: TicketId,
    },
    /// The inverse patch or its safety checks failed before a push.
    ExclusionBlocked {
        lease: Lease,
        reason: String,
        /// The inverse patch conflicts with later work at this head, or a check passes at this
        /// head and fails after the exclusion. A retry at the same head cannot succeed. An older
        /// daemon leaves it out, and the hub retries as before.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        conflict: bool,
    },
    /// One platform's part of a [`Recheck`]: the results that passed at the head, and why others
    /// have none.
    Rechecked {
        lease: Lease,
        passed: Vec<ResultKey>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        problems: Vec<String>,
    },
    Retain {
        lease: Lease,
        /// A definite rejection, or a different staging tip that fences the push.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rejected_at: Option<Commit>,
    },
    /// Check the claim, grant a short lease and record its first intent atomically.
    Append(Box<Append>),
    /// The landing of an adaptation the train owes, replayed onto the train's head as
    /// `commits`. The hub journals it as a repair, and its reply holds the lease for the push.
    /// No commits, with the head as the target, means that the train already has the change.
    Adopt {
        mutation: Mutation,
        commits: Vec<Commit>,
    },
    /// The landing of an owed adaptation conflicts with the train's head in `files`.
    AdoptConflict {
        lease: Lease,
        files: Vec<String>,
    },
    /// A clean replay with no tree change needs fresh covering passes.
    Forward {
        mutation: Mutation,
        passes: Vec<ResultKey>,
        displaced_catches: Vec<crate::ids::CheckName>,
    },
    /// No target means the replay or gate failed before any push.
    ForwardFailed {
        lease: Lease,
        base: Commit,
        target: Option<Commit>,
        remote: Commit,
        reason: String,
        /// The files that conflicted, or empty when staging kept moving. `None` when the
        /// replay's gate failed, or when the verifier is too old to say.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        conflicts: Option<Vec<String>>,
    },
    /// The checked join could not be built or failed its staging gate.
    JoinBlocked {
        lease: Lease,
        staging: Commit,
        reason: String,
    },
    /// A verifier began a step of the join. A diagnostic only: an older hub rejects this unknown
    /// variant, and the join goes on.
    JoinStep {
        lease: Lease,
        step: JoinStep,
    },
    Intent(Mutation),
    Observed {
        lease: Lease,
        effect: EffectId,
        remote: Option<Commit>,
    },
    Disposition {
        lease: Lease,
        disposition: Disposition,
    },
    /// An operator's remedy. The pin must still be the train's, so a request made before a
    /// repair or another recut cannot restart the new generation.
    Remedy {
        pin: Pin,
        remedy: Remedy,
        reason: String,
    },
    /// Read the latest train with every platform's evidence and its journal. Changes nothing.
    Show,
    /// Verdicts a verifier posts while its round runs (see [`partial`]). An older hub rejects
    /// this unknown variant, and the round reports only at its end, as before.
    Partial {
        lease: Lease,
        part: partial::Part,
    },
    /// The owner of portable families publishes their batches for this generation, in run
    /// order (see [`portable`]). A batch already queued keeps its row. An older hub rejects
    /// this unknown variant, and the owner then runs its batches alone as before.
    PortableQueue {
        lease: Lease,
        batches: Vec<portable::Batch>,
    },
    /// A canonical host or helper asks for the first free portable batch of the active
    /// generation among `families`, the families it can run, or of any family when empty.
    PortableTake {
        families: Vec<String>,
    },
    /// Extend the lease on a batch the machine holds.
    PortableRenew {
        pin: Pin,
        family: String,
        batch: u32,
    },
    /// The machine has run the batch, and its results are stored.
    PortableDone {
        pin: Pin,
        family: String,
        batch: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Response {
    pub version: u16,
    pub status: Status,
    /// The verifier must agree with the hub on which private ref it may replace.
    #[serde(default)]
    pub reference: String,
    /// The hash of the published obligations when the hub granted verification.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy_hash: Option<InputHash>,
    /// The previous reconciliation merge is the only non-landing in the cut.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joined: Option<Commit>,
    /// Only the first committed intent permits a push. A lost reply requires
    /// inspecting the remote, even if the writer still holds the lease.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub push_authorized: bool,
    /// Exact ordered changes after the cut, including every commit of a repair.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub train_commits: Vec<Commit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recovery: Option<Operation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub batch: Option<crate::protocol::hub::TipClaimReply>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lease: Option<Lease>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect: Option<Effect>,
    /// Original range for the claimed staging propagation, even when a
    /// later repair has already advanced the train. With a repair lease for an adaptation the
    /// train owes, the adaptation's landing on `staging`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forward: Option<Box<Append>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<LandingGroup>,
    /// Original groups to undo, in integration order, separate from cut membership.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclusions: Vec<LandingGroup>,
    /// The original failing checks of repairs in this cut must run again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rechecks: Vec<ResultKey>,
    /// With a verification lease: the checks that were obligations of this platform in an
    /// earlier generation of the same train, which stay obligations in every later one so that
    /// a repair can never select a failure away. Only generations that deferred checks list all
    /// their obligations here; any other generation lists its failures.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub obligations: Vec<CheckName>,
    /// With a verification lease: the checks of `obligations` that failed on this platform in an
    /// earlier generation. The verifier forces these whatever its budget, and charges the other
    /// earlier obligations to the budget, so a generation does not spend a whole budget again
    /// on top of the checks earlier generations selected.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub earlier_failures: Vec<CheckName>,
    /// With a verification lease: the checks upkeep switched off for this train when its repair
    /// window ended. A landing on `staging` whose gate passes such a check switches it back on,
    /// but the train does not carry that landing, so it would fail the check again and upkeep
    /// would switch it off again, round after round (release train 4, December 16). The verifier
    /// leaves these checks out of the train's listing whatever their switch now says.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub switched_off: Vec<CheckName>,
    /// With an attribution lease: the failures at the head that already have a culprit on record.
    /// After the repair window the verifier searches only these again, to revert their landings.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attributed: Vec<ResultKey>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dispositions: Vec<Disposition>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence: Vec<Evidence>,
    /// With a promotion lease: the platforms whose evidence seals the train
    /// (`Policy::train_verifiers`). The verifier cannot derive them, because
    /// the published policy leaves out canonical hosts that no train family
    /// needs. Empty from a hub that predates the field, which meant every
    /// canonical host.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub verifiers: BTreeSet<Os>,
    /// For [`Action::Show`]: the same report as `ignite fleet` shows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report: Option<Box<Report>>,
    /// For [`Action::Show`]: each platform's evidence for the latest train's pin, as counts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence_counts: Vec<EvidenceCount>,
    /// For [`Action::Show`]: the latest train's Git effects, in the order they were intended.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub journal: Vec<Effect>,
    /// For [`Action::Show`]: the operator remedies applied to the latest train, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub remedies: Vec<RemedyEntry>,
    /// For [`Action::EvidencePart`]: the indices of the upload's parts the hub holds, while it
    /// still lacks one. Empty once the hub has handled the joined evidence.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence_parts: Vec<u32>,
    /// For evidence: why the hub left out some of its checks, one sentence each. The hub keeps
    /// the rest of the evidence instead of refusing all of it (see the hub's `validate`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refused: Vec<String>,
    /// For [`Action::Show`]: each generation the latest train started after its cut, with its
    /// cause, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub generations: Vec<GenerationEntry>,
    /// For [`Action::Show`]: the steps of the latest train's join with `staging`, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub join_steps: Vec<JoinStepEntry>,
    /// For the portable actions: the lease granted and the batches still open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portable: Option<portable::Reply>,
}

impl super::Policy {
    /// Both the hub and a verifier hash the published policy, including its
    /// canonical roster. The maps and sets in the policy have stable ordering.
    /// The hub hands out the hash it keeps for the active train, which survives a
    /// change that [`Self::same_train_evidence`] allows.
    pub fn train_hash(&self) -> InputHash {
        use sha2::{Digest, Sha256};
        let bytes = serde_json::to_vec(self).expect("a policy serializes as JSON");
        InputHash::new(format!("{:x}", Sha256::digest(bytes))).expect("SHA-256 hex")
    }

    /// Whether evidence listed under `self` still verifies a train under `other`. They may
    /// differ only in the train's schedule and helpers: `interval_hours` says when the next
    /// train is cut, `repair_after_verdicts` says when a generation's failures start a repair,
    /// `repair_silent_minutes` says when a repair leaves a machine that stopped reporting,
    /// `defer_after_minutes` and `switch_off_unattributed` say what happens when a repair window
    /// ends, `deadline_minutes` says when the train stops waiting for checks beyond the mandatory
    /// ones, and `helpers` says which machines may run portable batches. They may also differ in
    /// what steers only candidate rounds, nightly sweeps and the weekly deletion batch:
    /// `rotation`, `advisory_families`, `matrix_minutes`, `behavior_paths` and
    /// `preserve_prefixes`. None of them changes which checks a train needs or what their
    /// verdicts are, so changing one must not restart a train's verification.
    pub fn same_train_evidence(&self, other: &Self) -> bool {
        self.without_schedule() == other.without_schedule()
    }

    /// The top-level fields of the policy whose change from `self` to `other` restarts a
    /// train's verification, by their names in the published JSON, for the train's journal.
    /// Empty when [`Self::same_train_evidence`] holds.
    pub fn train_evidence_changes(&self, other: &Self) -> Vec<String> {
        let fields = |policy: &Self| match serde_json::to_value(policy.without_schedule()) {
            Ok(serde_json::Value::Object(map)) => map,
            _ => serde_json::Map::new(),
        };
        let (before, after) = (fields(self), fields(other));
        let mut names: Vec<String> = before
            .keys()
            .chain(after.keys())
            .filter(|key| before.get(*key) != after.get(*key))
            .cloned()
            .collect();
        names.sort();
        names.dedup();
        names
    }

    fn without_schedule(&self) -> Self {
        let mut policy = self.clone();
        // Every field is named, so a new policy field does not compile until it is sorted here,
        // as the train's settings are below. On December 17, 2026 a four-line change to one
        // check family's candidate share, landed on staging at 2:53 PM Pacific, added the family
        // to `rotation`. The hub published it at 2:56 PM and restarted release train 7's
        // verification 88 minutes after its cut, though no train reads `rotation`. The new
        // generation's verdicts arrived only at the train's deadline, so its repair started
        // then and upkeep filed an incident at once.
        let super::Policy {
            candidate: _,
            train_version: _,
            full_train: _,
            verify_minutes,
            train: _,
            builds: _,
            native: _,
            train_platforms: _,
            rotation,
            family_shares: _,
            behavior_paths,
            preserve_prefixes,
            advisory_families,
            matrix_minutes,
            auto_freeze: _,
            protected: _,
        } = &mut policy;
        // `full_train` says whether the budget changes which evidence proves a train.
        *verify_minutes = None;
        rotation.clear();
        behavior_paths.clear();
        preserve_prefixes.clear();
        advisory_families.clear();
        matrix_minutes.clear();
        if let Some(settings) = &mut policy.train {
            // Every field is named, so a new `[train]` setting does not compile until it is
            // sorted here: cleared if it only schedules the train, kept if evidence listed
            // under the old value no longer proves the train. On December 17, 2026,
            // `repair_after_verdicts` was missing from this list, and turning it off at 8:23 AM
            // Pacific and back on at 9:17 AM restarted the verification of release trains 5 and
            // 6, though it only says when a repair starts.
            let Settings {
                reference: _,
                interval_hours,
                defer_after_minutes,
                switch_off_unattributed,
                repair_after_verdicts,
                repair_silent_minutes,
                deadline_minutes,
                helpers,
            } = settings;
            *interval_hours = 0;
            *defer_after_minutes = 0;
            *switch_off_unattributed = false;
            *repair_after_verdicts = false;
            *repair_silent_minutes = 0;
            *deadline_minutes = 0;
            helpers.clear();
        }
        policy
    }
}

/// Each canonical host must have finished the same generation. A pass for
/// another input or platform cannot cover a missing obligation.
pub fn sealed(
    pin: &Pin,
    hash: &InputHash,
    hosts: impl Iterator<Item = Os>,
    reports: &[Evidence],
) -> bool {
    use std::collections::HashSet;
    let mut remaining: HashSet<_> = hosts.collect();
    let mut obligations = HashSet::new();
    for report in reports {
        let passed: HashSet<_> = report.passed.iter().collect();
        if &report.pin != pin
            || &report.policy_hash != hash
            || !remaining.remove(&report.platform)
            || !report.listing_complete
            || !report.failed.is_empty()
            || report.required.len() != report.passed.len()
            || report.required.iter().any(|key| {
                key.platform.is_some_and(|os| os != report.platform)
                    || !obligations.insert((&key.check, key.platform))
                    || !passed.contains(key)
            })
        {
            return false;
        }
    }
    remaining.is_empty() && !obligations.is_empty()
}
