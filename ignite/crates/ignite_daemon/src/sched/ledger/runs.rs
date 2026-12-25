//! When a long command starts to count as `batch` (see `sched/runs.rs`).

use ignite_core::protocol::Class;
use ignite_core::time::Timestamp;

use super::super::{LONG_RUN_SECONDS, RunGrant};
use super::{Held, Ledger};

/// How far a command that counts as `batch` once it is long is from doing so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RunAge {
    /// An `ignite run` granted at this time, which still has the class it asked in.
    Since(Timestamp),
    /// An `ignite run` granted in a higher class that has gone on for [`LONG_RUN_SECONDS`].
    BecameBatch,
    /// A command of a justiciar ticket's `ignite test` or `ignite check` that began at `since`.
    /// Once that is long, the command gives cores back down to `first`.
    Test { since: Timestamp, first: u32 },
    /// A command of such a test that has gone on for [`LONG_RUN_SECONDS`].
    LongTest,
}

impl Held {
    /// Whether this grant counts as `batch` only because of its age, so that the floor keeps no
    /// cores free for it to grow into.
    pub(super) fn became_batch(&self) -> bool {
        matches!(self.run, Some(RunAge::BecameBatch | RunAge::LongTest))
    }

    /// Whether this grant gives back what it grew by even when `batch` work is left with less
    /// than its floor: a run that became `batch`. A long test stops at the floor.
    pub(super) fn gives_back_below_floor(&self) -> bool {
        self.run == Some(RunAge::BecameBatch)
    }
}

impl Ledger {
    /// Counts each run granted [`LONG_RUN_SECONDS`] ago or earlier, and each command of a
    /// justiciar's test that began that long ago, as `batch`, without urgency.
    pub(super) fn age_runs(&mut self, now: Timestamp) {
        let most = self.limits.max_per_command();
        for held in self.held.values_mut() {
            match held.run {
                Some(RunAge::Since(since))
                    if matches!(held.class, Class::Land | Class::Agent)
                        && now.seconds_since(since) >= LONG_RUN_SECONDS =>
                {
                    held.run = Some(RunAge::BecameBatch);
                }
                Some(RunAge::Test { since, first })
                    if now.seconds_since(since) >= LONG_RUN_SECONDS =>
                {
                    held.run = Some(RunAge::LongTest);
                    held.first = first.clamp(1, held.cores);
                    // Only an urgent command may hold more than the limit of one command.
                    held.grows_to = held.grows_to.map(|to| to.min(most));
                }
                _ => continue,
            }
            held.class = Class::Batch;
            held.urgency = None;
        }
    }

    /// Records when a run or a justiciar's test began, and the size its grant can shrink back to.
    pub(in crate::sched) fn adopt_run(&mut self, id: u64, run: RunGrant) {
        if let Some(held) = self.held.get_mut(&id) {
            if run.test {
                held.run = Some(RunAge::Test {
                    since: run.since,
                    first: run.first,
                });
            } else {
                held.run = Some(RunAge::Since(run.since));
                held.first = run.first.clamp(1, held.cores);
            }
        }
    }
}
