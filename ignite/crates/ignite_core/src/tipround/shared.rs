//! The hub selects one commit and keeps the budget and completion of each platform
//! until the round finishes. A second daemon can join without making a second cut.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub mod train;

use super::EarlyCut;
use crate::config::{Candidate, Config, Os};
use crate::ids::{CheckName, Commit};
use crate::protocol::hub::ResultKey;
use crate::time::Timestamp;

const LINUX_FIRST: [Os; 3] = [Os::Linux, Os::Macos, Os::Windows];

/// Treat an explicit map as the verifier roster. Otherwise use the first declared
/// machine per OS. Portable checks prefer Linux where its machine supports them, except in a
/// release train, where they prefer macOS (see [`Config::portable_verifier`]).
impl Config {
    /// A rollback of candidate selection also restores the legacy recovery rules.
    pub fn revert_first(&self) -> bool {
        self.effective_candidate().is_some_and(|p| p.revert_first)
    }

    pub fn candidate_hosts(&self) -> BTreeMap<Os, String> {
        let Some(policy) = self.effective_candidate() else {
            return BTreeMap::new();
        };
        if !policy.canonical_hosts.is_empty() {
            return policy.canonical_hosts.clone();
        }
        let mut hosts = BTreeMap::new();
        for (name, machine) in &self.machine {
            if let Some(os) = machine.os {
                hosts.entry(os).or_insert_with(|| name.clone());
            }
        }
        hosts
    }

    /// The platform whose canonical host lists and runs `family`'s portable checks in a
    /// candidate. A host whose `tip_families` leaves the family out does not verify it in tip
    /// rounds, so the family goes to the next host whose `families` and `tip_families` both name
    /// it. Only when no host does is it given to the first host whose `families` names it.
    ///
    /// Assigning by `families` alone gave the Linux host families its `tip_families` left out
    /// (black, rust-format, oracle and ignite among them): it never listed some and left others
    /// past its budget, and the macOS host waited for their results forever.
    ///
    /// A release train tries macOS first. The train needs the macOS host for its native
    /// checks anyway, while the Linux host's native checks are all deferred, so giving the
    /// portable families to Linux made every train wait for a second machine. On
    /// 2026-12-15 that held the 6 PM train for the six hours cygnus is off each evening.
    ///
    /// The owner holds a portable family's obligations in its evidence. With `[train] helpers`
    /// set, it is no longer the only machine that runs them: the hub leases the family's
    /// batches to any canonical host or helper that asks (see `train::portable`).
    pub fn portable_verifier(&self, family: &str) -> Option<Os> {
        let none = BTreeSet::new();
        let order = self.portable_order();
        self.portable_host(family, order, true, &none)
            .or_else(|| self.portable_host(family, order, false, &none))
    }

    /// Like [`Self::portable_verifier`], but skips platforms whose canonical hosts are offline in
    /// `off`. Falls back to [`Self::portable_verifier`] if every eligible host is offline.
    pub fn portable_verifier_without(&self, family: &str, off: &BTreeSet<Os>) -> Option<Os> {
        if off.is_empty() {
            return self.portable_verifier(family);
        }
        let order = self.portable_order();
        self.portable_host(family, order, true, off)
            .or_else(|| self.portable_host(family, order, false, off))
            .or_else(|| self.portable_verifier(family))
    }

    /// The platform whose canonical host runs a scheduled portable family outside tip rounds:
    /// the first whose `families` names it. Its `tip_families` does not matter there.
    pub fn portable_scheduler(&self, family: &str) -> Option<Os> {
        self.portable_host(family, LINUX_FIRST, false, &BTreeSet::new())
    }

    /// The order in which tip rounds offer portable families to the canonical hosts.
    fn portable_order(&self) -> [Os; 3] {
        if self.effective_train().is_some() {
            [Os::Macos, Os::Linux, Os::Windows]
        } else {
            LINUX_FIRST
        }
    }

    fn portable_host(
        &self,
        family: &str,
        order: [Os; 3],
        in_tip_rounds: bool,
        off: &BTreeSet<Os>,
    ) -> Option<Os> {
        let hosts = self.candidate_hosts();
        let names =
            |list: Option<&Vec<String>>| list.is_none_or(|list| list.iter().any(|f| f == family));
        order.into_iter().find(|os| {
            !off.contains(os)
                && hosts.get(os).is_some_and(|host| {
                    self.machine(host).is_none_or(|machine| {
                        names(machine.families.as_ref())
                            && (!in_tip_rounds || names(machine.tip_families.as_ref()))
                    })
                })
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Policy {
    pub candidate: Candidate,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub train_version: Option<u16>,
    /// Only an explicit opt-in requests cuts. A version alone advertises support.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub train: Option<train::Settings>,
    /// Changing from a sampled train to full validation invalidates its earlier evidence.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub full_train: bool,
    /// `[train] verify_minutes`, so the hub can tell a longer verification from a shorter one
    /// (see [`train::Budget`]). Absent from an older daemon's policy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verify_minutes: Option<u32>,
    /// Build obligations apply to both policies, including after a rollback.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub builds: BTreeSet<String>,
    /// Reviewed candidate families that require a separate pass on each named OS.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub native: BTreeMap<String, BTreeSet<Os>>,
    /// The platforms whose canonical hosts must report evidence before a train moves:
    /// those that some family in `native` names, and those that verify a portable family.
    /// Empty means every canonical host, as before the roster was published.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub train_platforms: BTreeSet<Os>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub rotation: BTreeSet<String>,
    /// Whether the reviewed gate policy enables weekly deletion batches.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub family_shares: bool,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub behavior_paths: BTreeSet<String>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub preserve_prefixes: BTreeSet<String>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub advisory_families: BTreeSet<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub matrix_minutes: BTreeMap<String, u32>,
    pub auto_freeze: bool,
    /// Absent on older writers. The hub must know the reviewed exemptions
    /// before accepting any request to switch off a check.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protected: Option<BTreeSet<String>>,
}

impl Policy {
    /// The canonical hosts a train waits for: `train_platforms` when it is published,
    /// otherwise every canonical host.
    pub fn train_verifiers(&self) -> BTreeMap<Os, String> {
        let hosts = &self.candidate.canonical_hosts;
        if self.train_platforms.is_empty() {
            return hosts.clone();
        }
        hosts
            .iter()
            .filter(|(os, _)| self.train_platforms.contains(os))
            .map(|(os, host)| (*os, host.clone()))
            .collect()
    }

    pub fn from_config(config: &Config) -> Self {
        let mut candidate = config.candidate.clone();
        candidate.canonical_hosts = config.candidate_hosts();
        Self {
            candidate,
            train_version: Some(train::VERSION),
            full_train: config
                .effective_train()
                .is_some_and(crate::config::Train::full_validation),
            verify_minutes: config.effective_train().map(|train| train.verify_minutes),
            train: config.effective_train().map(|settings| train::Settings {
                reference: config
                    .repository
                    .train
                    .clone()
                    .expect("validated train ref"),
                interval_hours: settings.interval_hours,
                defer_after_minutes: settings.defer_after_minutes,
                switch_off_unattributed: settings.switch_off_unattributed,
                repair_after_verdicts: settings.repair_after_verdicts,
                repair_silent_minutes: settings.repair_silent_minutes,
                deadline_minutes: settings.deadline_minutes,
                helpers: settings.helpers.clone(),
            }),
            builds: BTreeSet::new(),
            native: BTreeMap::new(),
            train_platforms: BTreeSet::new(),
            rotation: BTreeSet::new(),
            family_shares: config.family_shares(),
            behavior_paths: BTreeSet::new(),
            preserve_prefixes: BTreeSet::new(),
            advisory_families: BTreeSet::new(),
            matrix_minutes: BTreeMap::new(),
            protected: Some(config.rules.protected.iter().cloned().collect()),
            auto_freeze: config.effective_candidate().is_none() || config.rules.auto_freeze,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Command {
    Train(Box<train::Request>),
    Harness {
        commit: Commit,
        platform: Os,
        faults: Vec<Harness>,
    },
    /// Each new worker invocation supersedes older attempts for the same OS.
    Begin {
        commit: Commit,
        platform: Os,
    },
    Attempt {
        serial: u64,
        request: Box<Self>,
    },
    /// A canonical verifier checked in Git that master contains this watermark.
    Advanced {
        platform: Os,
        master: Commit,
        watermark: Commit,
    },
    /// The build checks switched off by upkeep whose repair has since landed.
    OffBuilds {
        checks: Vec<CheckName>,
    },
    /// A fresh successful run on a descendant of the repair.
    BuildPassed {
        platform: Os,
        key: ResultKey,
        repair: BuildRepair,
        commit: Commit,
    },
    /// The commits after master, oldest first, exclude unrelated reports.
    Poll {
        master: Commit,
        staging: Commit,
        history: Vec<Commit>,
        platform: Os,
        /// The newest `staging` commit at which this verifier saw every build check pass. The
        /// hub cuts early once it follows a commit whose build checks failed
        /// ([`super::EarlyCut::BuildRestored`]).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        built: Option<Commit>,
        revert: bool,
    },
    /// Culprit probes and revert preflights are new executions, even
    /// when another probe already paid for the same check name.
    Probe {
        platform: Os,
        checks: Vec<CheckName>,
    },
    /// Confirm that a completed round still holds its uncached proofs.
    Confirm {
        commit: Commit,
        platform: Os,
        uncached: Vec<ResultKey>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        waived: Vec<super::waiver::Missing>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        advisories: Vec<ResultKey>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        nightly: Vec<ResultKey>,
    },
    /// Persist the exact nightly selection before any verifier can rely on it.
    Nightly {
        commit: Commit,
        platform: Os,
        checks: Vec<ResultKey>,
    },
    /// Reserve the estimated CPU cost of each named check once per platform.
    Reserve {
        commit: Commit,
        platform: Os,
        checks: Vec<(CheckName, f64)>,
    },
    /// A cache-disabled result can answer only its exact key in this pin.
    Evidence {
        commit: Commit,
        platform: Os,
        passed: Vec<ResultKey>,
    },
    /// Only a canonical verifier of this pin can request a switch. The
    /// hub checks the record and the open ticket inside the same transaction.
    Defer {
        commit: Commit,
        platform: Os,
        check: CheckName,
    },
    /// No local work is left. A peer still owes listings, results or a search.
    Waiting {
        commit: Commit,
        platform: Os,
    },
    /// Read the hub's current diagnosis without joining the round.
    Recovery,
    /// The exact required build checks passed at this pin.
    Restored {
        commit: Commit,
        platform: Os,
    },
    /// A terminal report includes the inputs that remain broken after
    /// automatic recovery. Older writers can still send Finished.
    Blocked {
        commit: Commit,
        platform: Os,
        broken_build: bool,
        /// Every failure, incomplete run and check with an open regression, and at most
        /// `MAX_OBSTACLES` checks with no result. An older daemon sent every check.
        obstacles: Vec<Obstacle>,
        /// How many more checks with no result the verifier left out of `obstacles`.
        #[serde(default, skip_serializing_if = "is_zero")]
        omitted: u32,
    },
    /// A failure cannot release the pin before all canonical searches finish.
    Finished {
        commit: Commit,
        platform: Os,
        broken_build: bool,
    },
    Urgent {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        staging: Option<Commit>,
        commit: Commit,
        reason: EarlyCut,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Reply {
    /// A verifier that read a disabled switch still needs the original roster
    /// and private ref to recover journaled writes after a restart.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draining: Option<Box<Policy>>,
    /// The active train's budget while a longer one waits for the next cut, in a reply to
    /// [`Command::Recovery`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub budget: Option<train::Budget>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub train: Option<Box<train::Response>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub advisories: Vec<ResultKey>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nightly: Option<Vec<ResultKey>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub waivers: Vec<super::waiver::PlatformWaiver>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waiver_confirmation: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub watermark: Option<Commit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub serial: Option<u64>,
    /// Witnesses still required from this prefix. An older hub sends no evidence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub displaced_catches: Option<std::collections::BTreeSet<CheckName>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery: Option<Recovery>,
    /// The newest `staging` commit at which a verifier saw every build check pass, in a reply
    /// to [`Command::Recovery`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub built: Option<Commit>,
    /// The latest finished tip if it failed and is still outside master. A newer
    /// candidate may already be running when status asks for recovery.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed_tip: Option<Commit>,
    /// Failing checks at `failed_tip` that are not switched off and have no open regression.
    #[serde(default)]
    pub unowned_failures: usize,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub builds: BTreeMap<CheckName, BuildRepair>,
    /// A poll found an urgent cut waiting behind the selected pin.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending_cut: Option<EarlyCut>,
    pub selected: Option<Commit>,
    pub admitted: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disposition: Option<Disposition>,
    /// Only a hub with the current recovery policy can confirm a revert.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revert_first: Option<bool>,
    pub shortfall: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub passed: Vec<ResultKey>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Disposition {
    Keep,
    NeedsTicket,
    Off,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Status {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub train: Option<Box<train::Status>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery: Option<Recovery>,
    pub policy: Policy,
    pub pinned: Option<Commit>,
    pub completed: BTreeSet<Os>,
    pub oldest_pending: Option<Timestamp>,
    pub latest_pending: Option<Commit>,
    pub waiting: usize,
    pub urgent: Option<EarlyCut>,
    pub reserved_cpu_s: f64,
    pub blocked: Option<String>,
}

/// A subsequent switch or a new landing on the same ticket invalidates a pending run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildRepair {
    pub switch: i64,
    pub landed: Commit,
}

/// The most reports of missing results that an incident keeps as examples, and that a verifier
/// sends in one report. A repair, an input conflict or an infrastructure failure must remain
/// visible even after the sample fills. A round whose CPU budget admits only part of a large
/// set of cache misses leaves the rest without a result: on 2026-12-13 a client change missed
/// the cache for about 235,000 checks, and the verifier reported 236,933 of them in one
/// request.
pub const MAX_OBSTACLES: usize = 32;

/// The cause a verifier gives a required build check that failed on the candidate.
pub const BUILD_FAILURE: &str = "build failure";

/// The cause a verifier gives any other required check that failed on the candidate.
pub const FAILED_CHECK: &str = "failed check";

/// Whether `cause` reports a check that ran and failed, as opposed to one with no verdict.
/// A candidate held back only by checks without a verdict can be verified further at the
/// same commit, while a failure needs a repair or a revert first.
pub fn failed(cause: &str) -> bool {
    cause == BUILD_FAILURE || cause == FAILED_CHECK
}

/// The original report for a check with no local or peer result.
pub const MISSING_RESULT: &str = "missing listing or peer result";

/// The start of every cause a current verifier gives a check that has no result, followed by
/// the reason: it had no listing, its machine left it unrun, or its peer has not reported it.
pub const NO_RESULT: &str = "no result: ";

/// Whether `cause` reports a check with no result and no known action. The hub keeps a sample
/// of these obstacles and counts the rest.
pub fn missing_result(cause: &str) -> bool {
    cause == MISSING_RESULT || cause.starts_with(NO_RESULT)
}

/// A check or resource that prevented a platform from promoting a candidate.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Obstacle {
    pub check: CheckName,
    pub cause: String,
    pub inputs: Vec<String>,
    /// The check is a build check that failed at the `staging` tip. A report from a writer
    /// that names the flag otherwise reads as `false`.
    #[serde(default)]
    pub broken_build: bool,
    pub infrastructure: bool,
    pub repair: Option<String>,
}

/// The live incident on the oldest landing outside master. The timestamps
/// are hub times. A poll, a claim renewal and a heartbeat are not evidence.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recovery {
    pub oldest: Commit,
    pub accepted_at: Timestamp,
    pub master: Commit,
    pub candidate: Commit,
    pub last_evidence_at: Timestamp,
    pub owner: Option<String>,
    /// Missing results reported by the verifiers without an error or a repair.
    /// Exact keys and reservations stay with the candidate, outside this diagnosis.
    #[serde(default)]
    pub missing_results: u64,
    pub obstacles: Vec<Obstacle>,
    pub resource: String,
    pub next_action: String,
    pub deadline: Timestamp,
    /// A projection for the work already reserved, using the observed
    /// CPU service rate on this pin. Further listings can add more work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimated_reserved_finish_at: Option<Timestamp>,
    pub empty_rounds: u32,
    pub ticket: Option<String>,
    /// When a build check first failed at the candidate: the `staging` tip does not compile.
    #[serde(default)]
    pub build_broken_at: Option<Timestamp>,
    pub broken_commit: Option<Commit>,
    /// Reports outside the sample. Older hubs also counted other omitted causes.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub omitted_obstacles: u32,
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_zero(count: &u32) -> bool {
    *count == 0
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Harness {
    pub key: ResultKey,
    pub detail: String,
}
