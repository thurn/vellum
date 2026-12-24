//! Ending the processes left in a landing tree that nothing owns, and naming those that keep one
//! from being leased.
//!
//! A command can leave a process behind in a landing tree, such as a test that started a shell
//! and was killed before it ended it. [`Trees::free_dead_owners`] ends such processes only while
//! the tree's row still names the verb that left them. On December 23, 2026 two of them outlived
//! the lease on one of a machine's two landing trees. Every later lease refused that tree
//! because a process worked in it, and nothing was left to end the process, so finished landings
//! waited 30 minutes at a time for the other tree, which a tip round held for over two hours.
//!
//! Commands that Ignite supervises hold the tree's command lock (see [`super::slots`]), and the
//! caller holds that lock alone, so none of them runs here. A process still in the tree is
//! spared when any of these owns it:
//!
//! - a step running in the tree;
//! - this process, or the process of a verb whose handle is `running`, from which it descends;
//! - an `ignite` process outside the tree from which it descends, such as a verb process whose
//!   handle a daemon ended by mistake, or a supervisor that outlived its daemon.
//!
//! An `ignite` client in the tree, its ancestors and the rest of its command line never block
//! a lease (see [`super::slots`]), so they are not ended either.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

use ignite_core::ids::TreeId;
use ignite_core::traits::Result;
use ignite_os::Native;
use ignite_os::occupants::{Occupant, Occupants as _};
use ignite_store::local::handles as handle_store;

use super::{GRACE, Locked, Trees, store_error};

/// How often, and how many times, a lease looks again for a process that was killed.
const GONE_POLL: Duration = Duration::from_millis(20);
const GONE_TRIES: u32 = 50;

/// The most characters of a command line that a refusal shows.
const COMMAND_CHARS: usize = 160;

impl Trees {
    /// Whether no process stops a lease of the landing tree `tree` at `path` once the leftover
    /// ones are ended (see the module documentation). The caller holds the tree's command lock
    /// exclusively and has found no build, copy or supervised command there.
    pub(super) fn clear_leftovers(
        &self,
        locked: &Locked,
        tree: &TreeId,
        path: &Path,
    ) -> Result<bool> {
        let occupants = self.tree_occupants(tree, path)?;
        if occupants.is_empty() {
            return Ok(true);
        }
        let own = crate::steps::current();
        let works_here = self.inner.steps.in_tree(tree, path).iter().any(|activity| {
            own.as_ref()
                .is_none_or(|own| !std::sync::Arc::ptr_eq(own, activity))
        });
        if works_here || Self::any_owned(locked, path, &occupants)? {
            return Ok(false);
        }
        for occupant in &occupants {
            eprintln!(
                "ignite: ending {} left in landing tree {tree}, which nothing owns",
                describe(occupant)
            );
        }
        let pids: Vec<u32> = occupants.iter().map(|occupant| occupant.pid).collect();
        if let Err(error) = Native.end(&pids, GRACE) {
            eprintln!("ignite: a process left in landing tree {tree} was not ended: {error}");
            return Ok(false);
        }
        // A killed process stays listed until the system has torn it down.
        for _ in 0..GONE_TRIES {
            if self.tree_processes_clear(tree, path)? {
                return Ok(true);
            }
            std::thread::sleep(GONE_POLL);
        }
        Ok(false)
    }

    /// Whether any of `occupants` descends from a process that still owns its work.
    fn any_owned(locked: &Locked, tree: &Path, occupants: &[Occupant]) -> Result<bool> {
        let mut owners = BTreeSet::from([std::process::id()]);
        let running = handle_store::running(&locked.db).map_err(|e| store_error(&e))?;
        owners.extend(
            running
                .iter()
                .filter_map(|row| u32::try_from(row.pid?).ok()),
        );
        let ignite = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.file_name().map(ToOwned::to_owned));
        let tree = ignite_os::paths::canonicalize(tree).unwrap_or_else(|_| tree.to_owned());
        let owns = |pid: u32| {
            owners.contains(&pid)
                || Native
                    .process(pid)
                    .and_then(|process| process.executable)
                    .is_some_and(|exe| {
                        exe.file_name() == ignite.as_deref() && !exe.starts_with(&tree)
                    })
        };
        Ok(occupants
            .iter()
            .any(|occupant| descends(occupant.pid, &|pid| Native.parent(pid), &owns)))
    }

    /// What keeps a landing tree that no lease holds from being leased: the processes in it, or
    /// the command that holds its lock. `None` when nothing does.
    pub(super) fn blocked_by(&self, tree: &TreeId, path: &Path) -> Result<Option<String>> {
        let occupants = self.tree_occupants(tree, path)?;
        if !occupants.is_empty() {
            let processes: Vec<String> = occupants.iter().map(describe).collect();
            return Ok(Some(format!("blocked by {}", processes.join(" and "))));
        }
        let free = !path.exists() || super::slots::try_exclusive(path)?.is_some();
        Ok((!free).then(|| "blocked by a command that holds its lock".to_owned()))
    }
}

/// Whether `pid` or one of its ancestors satisfies `owns`.
fn descends(pid: u32, parent: &dyn Fn(u32) -> Option<u32>, owns: &dyn Fn(u32) -> bool) -> bool {
    let mut seen = BTreeSet::new();
    let mut at = Some(pid);
    while let Some(pid) = at.filter(|&pid| pid > 1 && seen.insert(pid)) {
        if owns(pid) {
            return true;
        }
        at = parent(pid);
    }
    false
}

/// A process by its command, its PID and how long it has run.
fn describe(occupant: &Occupant) -> String {
    let Some(process) = Native.process(occupant.pid) else {
        return super::slots::describe_occupant(occupant);
    };
    if process.command.is_empty() {
        return super::slots::describe_occupant(occupant);
    }
    let mut command: String = process.command.chars().take(COMMAND_CHARS).collect();
    if command.len() < process.command.len() {
        command.push_str("...");
    }
    let minutes = process.age.as_secs() / 60;
    format!(
        "`{command}` (PID {}, running for {} h {} min)",
        occupant.pid,
        minutes / 60,
        minutes % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_process_descends_from_an_owner_through_any_number_of_parents() {
        // 40 was started by 30, by 20, by 10. 50's parent exited, so process 1 adopted it.
        let parent = |pid| match pid {
            40 => Some(30),
            30 => Some(20),
            20 => Some(10),
            50 => Some(1),
            _ => None,
        };
        assert!(descends(40, &parent, &|pid| pid == 20));
        assert!(descends(20, &parent, &|pid| pid == 20));
        assert!(!descends(50, &parent, &|pid| pid == 20));
        // Process 1 adopts every orphan, so it owns none of them.
        assert!(!descends(50, &parent, &|pid| pid == 1));
        // A reused PID can close a loop.
        assert!(!descends(60, &|pid| Some(pid ^ 1), &|_| false));
    }
}
