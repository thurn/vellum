//! The grant of a command that gives something up while it waits for its cores
//! ([`Yields`]), such as a build its output directories.

use std::path::PathBuf;
use std::sync::Arc;

use ignite_core::protocol::Class;
use ignite_core::time::Timestamp;
use ignite_core::traits::{CommandSpec, Yields};

use super::SupervisedLauncher;
use super::begin::Granted;
use super::grants::GrantGuard;
use crate::sched::RunGrant;

/// A grant that is given back when dropped, with the class and the run record of [`Granted`].
pub(super) type Held = (GrantGuard, Class, Option<RunGrant>);

impl SupervisedLauncher {
    /// [`SupervisedLauncher::grant`]. When the cores are not free at once, the command waits
    /// without `held`. If it cannot have `held` back when they come, it returns them, waits
    /// for `held`, and asks again as if first asked for at the same time.
    pub(super) fn grant_yielding(
        &self,
        spec: &CommandSpec,
        shrinks: bool,
        cores_file: Option<&PathBuf>,
        since: Option<Timestamp>,
        cancelled: &dyn Fn() -> bool,
        held: Option<&dyn Yields>,
    ) -> Option<Held> {
        let since = since.or_else(|| Some(self.scheduler.as_ref()?.now()));
        let grant = |cancelled: &dyn Fn() -> bool| {
            let granted = self.grant(spec, shrinks, cores_file.cloned(), since, cancelled)?;
            let Granted { grant, class, run } = granted;
            let guard = GrantGuard::new(self.scheduler.as_ref().map(Arc::clone), grant);
            Some((guard, class, run))
        };
        let Some(held) = held else {
            return grant(cancelled);
        };
        while !cancelled() {
            // A request that is cancelled from the start gets what is free now, or nothing.
            if let Some(granted) = grant(&|| true) {
                return Some(granted);
            }
            held.give_up();
            let granted = grant(cancelled)?;
            if held.take_back() {
                return Some(granted);
            }
            drop(granted);
            if !held.wait_for_turn() {
                return None;
            }
        }
        None
    }
}

#[cfg(test)]
#[path = "yielding_tests.rs"]
mod tests;
