//! The hub selects one commit and keeps the budget and completion of each platform
//! until the round finishes. A second daemon can join without making a second cut.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

use super::EarlyCut;
use crate::config::{Candidate, Config, Os};
use crate::ids::{CheckName, Commit};
use crate::protocol::hub::ResultKey;
use crate::time::Timestamp;

/// Treat an explicit map as the verifier roster. Otherwise use the first declared
/// machine per OS. Portable checks prefer Linux where its machine supports them.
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

    pub fn portable_verifier(&self, family: &str) -> Option<Os> {
        let hosts = self.candidate_hosts();
        [Os::Linux, Os::Macos, Os::Windows].into_iter().find(|os| {
            hosts.get(os).is_some_and(|host| {
                self.machine(host)
                    .and_then(|machine| machine.families.as_ref())
                    .is_none_or(|list| list.iter().any(|f| f == family))
            })
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Policy {
    pub candidate: Candidate,
    pub auto_freeze: bool,
    /// Absent on older writers. The hub must know the reviewed exemptions
    /// before accepting any request to switch off a check.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protected: Option<BTreeSet<String>>,
}

impl Policy {
    pub fn from_config(config: &Config) -> Self {
        let mut candidate = config.candidate.clone();
        candidate.canonical_hosts = config.candidate_hosts();
        Self {
            candidate,
            protected: config
                .revert_first()
                .then(|| config.rules.protected.iter().cloned().collect()),
            auto_freeze: config.effective_candidate().is_none() || config.rules.auto_freeze,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Command {
    /// The commits after master, oldest first, exclude unrelated reports.
    Poll {
        master: Commit,
        staging: Commit,
        history: Vec<Commit>,
        platform: Os,
        green: Option<Commit>,
        revert: bool,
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
    /// A failure cannot release the pin before all canonical searches finish.
    Finished {
        commit: Commit,
        platform: Os,
        broken_build: bool,
    },
    Urgent {
        commit: Commit,
        reason: EarlyCut,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Reply {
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
