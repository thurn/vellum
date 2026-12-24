//! The rules for `ignite run`, whose commands are of any kind and length.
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

use ignite_core::time::Timestamp;
use serde::{Deserialize, Serialize};

use super::{GrantRequest, Limits, Scheduler};

/// How long an `ignite run` may go on before it counts as `batch`.
pub const LONG_RUN_SECONDS: f64 = 15.0 * 60.0;

/// What an `ignite run` was granted, kept in its `spec.json` for the next daemon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunGrant {
    /// When it was granted, from which [`LONG_RUN_SECONDS`] counts.
    pub since: Timestamp,
    /// The cores it started with. What it holds beyond them it can give back.
    pub first: u32,
    /// The most cores it may hold.
    pub limit: u32,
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
        })
    }
}
