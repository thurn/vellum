//! The rules for commands that hold cores for a long time: an `ignite run`, whose command is of
//! any kind and length, and a test that a justiciar ticket starts.
//!
//! On December 24, 2026 a sweep of 44 checks, started with `ignite run`, held six of one
//! machine's eight shared cores for 111 minutes while every landing there built on one or two. It
//! belonged to a justiciar ticket, so it was scheduled as an emergency ([`super::Urgency`]): such a
//! command may take every shared core and gives none back. So:
//!
//! - A run without `--grows` keeps the threads it started with, whatever its grant does later. It
//!   holds at most the `batch` floor or the limit of one command, whichever is less
//!   ([`Limits::max_for`]), also when it is urgent.
//! - A run that has gone on for [`LONG_RUN_SECONDS`] counts as `batch` and loses its urgency
//!   ([`super::Ledger::step`]). A run with `--hang-limit` asks as `batch` from the start. So
//!   while a higher class waits, the next such run starts only within the `batch` floor.
//! - A run that became `batch` this way does not have cores of the floor kept free for it to
//!   grow into, and gives back what it grew by even below the floor. Only its class for later
//!   requests changes: it gets no reservation it did not have.
//! - The next daemon reads the run's start and limit from its `spec.json` ([`RunGrant`]).
//!
//! The same evening a justiciar ticket's `ignite test` of 39 slow checks held five of that
//! machine's shared cores for two and a half hours, and landings there waited 310 minutes for
//! cores in one of them. So an `ignite test` or `ignite check` that is urgent only because its
//! ticket is a justiciar's (`supervise/priority.rs`) also counts as `batch`, without urgency, once
//! it has gone on for [`LONG_RUN_SECONDS`]:
//!
//! - The time counts from when the verb began, not from each command's grant, because a test runs
//!   many commands. Those it starts later ask as `batch`.
//! - A command that rereads its cores file ([`GrantRequest::grows`]) starts fewer checks at once
//!   when its grant shrinks. So while a higher class waits it gives cores back until all `batch`
//!   work is within the floor, whatever size it started at, and grows again afterwards to at
//!   most the limit of one command. Any other command gives back only what it grew by.

use ignite_core::time::Timestamp;
use serde::{Deserialize, Serialize};

use super::{GrantRequest, Limits, Scheduler};

/// How long an `ignite run`, or a justiciar ticket's test, may go on before it counts as `batch`.
pub const LONG_RUN_SECONDS: f64 = 15.0 * 60.0;

/// What an `ignite run` or a command of a justiciar's test was granted, kept in its `spec.json`
/// for the next daemon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunGrant {
    /// When the run was granted, or the test's verb began, from which [`LONG_RUN_SECONDS`] counts.
    pub since: Timestamp,
    /// The cores it started with, or one for a test's command that can run on fewer than it
    /// started with. What it holds beyond them it can give back.
    pub first: u32,
    /// The most cores it may hold.
    pub limit: u32,
    /// This is a command of a justiciar's test, not an `ignite run`. Left out when false, so that
    /// a file reads the same as one from a daemon that recorded only runs.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub test: bool,
}

impl Limits {
    /// The most cores an `ignite run` without `--grows` may hold.
    pub(super) fn max_fixed_run(&self) -> u32 {
        self.max_per_command().min(self.floor.batch.max(1))
    }
}

impl Scheduler {
    /// The record of a run just granted `first` cores for `request`.
    pub(crate) fn run_grant(&self, request: &GrantRequest, first: u32) -> Option<RunGrant> {
        request.run.then(|| RunGrant {
            since: self.clock.now(),
            first,
            limit: self.lock().ledger.limits().max_for(request),
            test: false,
        })
    }

    /// Records that grant `id`, just made with `cores` cores for `request`, is of a justiciar's
    /// test that began at `since`, and returns the record for the next daemon.
    pub(crate) fn test_grant(
        &self,
        id: u64,
        request: &GrantRequest,
        cores: u32,
        since: Timestamp,
    ) -> RunGrant {
        let mut state = self.lock();
        let run = RunGrant {
            since,
            first: if request.grows { 1 } else { cores },
            limit: state.ledger.limits().max_for(request),
            test: true,
        };
        state.ledger.adopt_run(id, run);
        run
    }
}
