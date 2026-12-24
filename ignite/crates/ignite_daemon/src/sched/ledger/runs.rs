//! When an `ignite run` starts to count as `batch` (see `sched/runs.rs`).

use ignite_core::protocol::Class;
use ignite_core::time::Timestamp;

use super::super::{LONG_RUN_SECONDS, RunGrant};
use super::{Held, Ledger};

/// How far an `ignite run` is from counting as `batch`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RunAge {
    /// It was granted at this time, and still has the class it asked in.
    Since(Timestamp),
    /// It was granted in a higher class and has gone on for [`LONG_RUN_SECONDS`].
    BecameBatch,
}

impl Held {
    /// Whether this is a run that counts as `batch` only because of its age.
    pub(super) fn became_batch(&self) -> bool {
        self.run == Some(RunAge::BecameBatch)
    }
}

impl Ledger {
    /// Counts each run granted [`LONG_RUN_SECONDS`] ago or earlier as `batch`, without urgency.
    pub(super) fn age_runs(&mut self, now: Timestamp) {
        for held in self.held.values_mut() {
            if let Some(RunAge::Since(since)) = held.run
                && matches!(held.class, Class::Land | Class::Agent)
                && now.seconds_since(since) >= LONG_RUN_SECONDS
            {
                held.class = Class::Batch;
                held.urgency = None;
                held.run = Some(RunAge::BecameBatch);
            }
        }
    }

    /// Records when an adopted run was granted, and the size it can shrink back to.
    pub(in crate::sched) fn adopt_run(&mut self, id: u64, run: RunGrant) {
        if let Some(held) = self.held.get_mut(&id) {
            held.run = Some(RunAge::Since(run.since));
            held.first = run.first.clamp(1, held.cores);
        }
    }
}
