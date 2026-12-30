//! The original failing checks of a deferred landing, run again before a train is held for it.
//!
//! Every train excludes a landing that an earlier train deferred and that stayed on staging. When
//! later work changed the same lines, the inverse patch conflicts, and when later work needs the
//! landing, a check that passes at the head fails without it. Neither conflict says whether the
//! failure is still there, because the cut may already contain its fix. So each platform first
//! runs the checks that failed on it, at the head where the exclusion conflicted.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{Operation, Record};
use crate::config::Os;
use crate::protocol::hub::ResultKey;
use crate::time::Timestamp;

/// How long a platform may take to begin its part before the train is held without its answer. A
/// platform that is running its checks holds a lease and is waited for.
pub const RECHECK_MINUTES: u32 = 30;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recheck {
    /// The original failing results that each platform has yet to run again.
    pub waiting: BTreeMap<Os, Vec<ResultKey>>,
    /// The passes reported so far, keyed by their inputs at the head.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub passed: Vec<ResultKey>,
    /// Why a check has no pass, one sentence each.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub problems: Vec<String>,
    /// When the train stops waiting for a platform that has not begun.
    pub until: Timestamp,
}

impl Record {
    /// The recheck that the train waits for at its current head.
    #[must_use]
    pub fn recheck(&self) -> Option<&Recheck> {
        self.exclusion_conflict
            .as_ref()
            .filter(|conflict| conflict.head == self.pin.head)?
            .recheck
            .as_ref()
    }

    /// The recheck that `platform` still owes the train. A verifier reads it from the record
    /// instead of being handed the operation, so that an older daemon, which does not know the
    /// operation, can still read the hub's reply.
    #[must_use]
    pub fn owes_recheck(&self, platform: Os) -> Option<Operation> {
        self.recheck()?
            .waiting
            .contains_key(&platform)
            .then_some(Operation::Recheck(platform))
    }
}

/// Whether `result` is a result of the same check on the same platform as `original`, whatever
/// its inputs. The inputs differ because the head is not the commit where the check failed.
#[must_use]
pub fn reruns(result: &ResultKey, original: &ResultKey) -> bool {
    result.check == original.check && result.platform == original.platform
}
