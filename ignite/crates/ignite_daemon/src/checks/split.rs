//! Splitting a family's run into several commands when one would pass the system's limit on the
//! length of a command line.
//!
//! A `jsonl` family's run command names each check as an argument, and a `nextest` family's
//! names each test in its filter. Windows refuses to start a process whose command line is over
//! 32,767 characters (`ERROR_FILENAME_EXCED_RANGE`, "The filename or extension is too long").
//! macOS enforces a 1 MiB `ARG_MAX` (`1,048,576` bytes) across `argv` strings, `argv` pointers,
//! and the process environment, so large families such as `client-interface` (11,000+ checks
//! totaling nearly 1 MB of names) fail `execve` with `E2BIG` if run in a single invocation.
//! Linux also refuses any one argument over 128 KiB (`MAX_ARG_STRLEN`, 131,072 bytes), and a
//! `nextest` family's filter is one argument: the `rust` family's filter for 1,766 tests was
//! 186 KB, and its command never started. So on every platform the checks are run in as many commands as keep each line under
//! [`MAX_COMMAND_LINE`], one after another, and each result stays with its own command.

use std::ops::Range;
use std::path::PathBuf;

use ignite_core::ids::RecordId;
use ignite_core::manifest::{Adapter, Family, Kind};
use ignite_core::traits::RunResult;

use super::execute::interrupted;
use super::{CheckRun, Checks, Keyed, OpenTree, Reported, RunOptions, adapters};
use crate::server::Context;

/// The longest command line a family's run may have, in bytes: Windows's 32,767-character limit
/// with room for quoting; on Linux, below the 128 KiB limit on one argument, which a `nextest`
/// filter is; and on macOS a bounded size well below its 1 MiB `ARG_MAX` to leave headroom for
/// `argv` pointers and environment variables.
const MAX_COMMAND_LINE: usize = if cfg!(windows) {
    30_000
} else if cfg!(target_os = "linux") {
    120_000
} else {
    200_000
};

// A whole command line within the limit holds no argument longer than it.
#[cfg(target_os = "linux")]
const _: () = assert!(MAX_COMMAND_LINE < 131_072);

/// Each command owns a contiguous slice of the request, including the
/// checks it never reported. The hub may assign an ID to just one slice.
pub(super) struct Command {
    pub count: usize,
    pub reported: Vec<Reported>,
    pub output: RunResult,
    pub record: Option<RecordId>,
    pub unbuilt: bool,
}

impl Checks {
    /// The target directories of the products `family` needs, in `tree`.
    pub(super) fn target_dirs(&self, tree: &OpenTree, family: &Family) -> Vec<PathBuf> {
        let mut dirs: Vec<PathBuf> = family
            .needs
            .iter()
            .filter_map(|n| self.settings.manifest.products.get(n))
            .flat_map(|p| p.outputs.iter().map(|o| tree.path.join(o)))
            .collect();
        dirs.sort();
        dirs.dedup();
        dirs
    }

    /// Run every part before judging any reports. As with a single command,
    /// cancellation leaves the entire attempt unanswered.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn run_family(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        name: &str,
        family: &Family,
        checks: &[Keyed],
        options: &RunOptions,
        run: &mut CheckRun,
        repaired: &mut bool,
    ) -> Option<Vec<Command>> {
        let parts = command_parts(family, checks);
        let mut commands = Vec::with_capacity(parts.len());
        for part in parts {
            let count = part.len();
            let (reported, output, record, unbuilt) = self.run_family_built(
                ctx,
                tree,
                name,
                family,
                &checks[part],
                options,
                run,
                repaired,
            );
            run.spend(name, &output.usage);
            if interrupted(&output) {
                return None;
            }
            commands.push(Command {
                count,
                reported,
                output,
                record,
                unbuilt,
            });
        }
        Some(commands)
    }
}

/// A native sweep loses the command in flight when a landing needs its tree or the daemon
/// restarts, and keeps the results of every batch before it.
/// Bound the checks at risk even when thousands of short names fit on one line.
pub(super) const NATIVE_BATCH: usize = 256;

/// The checks one command of `family`'s native sweep runs.
///
/// An exploration's checks are coarse: a `client-corpus` check sweeps every card of one crate
/// and took about 5 minutes on a Mac, so 256 of them would be hours. All 44 of its checks ran
/// as one command on the Linux host for four hours, until the host went offline, and the
/// sweep stored no result. So an exploration stores each check's result before the next runs.
fn native_batch(family: &Family) -> usize {
    if family.kind == Kind::Exploration {
        1
    } else {
        NATIVE_BATCH
    }
}

pub(super) fn native_batches(
    family: &Family,
    pending: Vec<Keyed>,
) -> impl Iterator<Item = Vec<Keyed>> {
    let parts = command_parts(family, &pending);
    let batch = native_batch(family);
    let mut checks = pending.into_iter();
    parts
        .into_iter()
        .flat_map(move |part| {
            (0..part.len())
                .step_by(batch)
                .map(move |start| (part.len() - start).min(batch))
        })
        .map(move |count| checks.by_ref().take(count).collect())
}

fn command_parts(family: &Family, checks: &[Keyed]) -> Vec<Range<usize>> {
    let fixed = adapters::words(family.run.as_deref().unwrap_or_default())
        .iter()
        .map(|word| word.len() + 1)
        .sum();
    let lengths: Vec<usize> = checks.iter().map(|k| check_length(family, k)).collect();
    chunks(fixed, &lengths, MAX_COMMAND_LINE)
}

/// The bytes one check adds to its family's run command, including per-argument pointer overhead
/// so Unix `ARG_MAX` accounting includes `argv` pointers.
fn check_length(family: &Family, check: &Keyed) -> usize {
    match (&family.adapter, &check.listed.target) {
        // ` | (binary_id(=<id>) & test(=<test>))` in the filter.
        (Adapter::Nextest, Some(target)) => target.binary_id.len() + target.test.len() + 32,
        // The check's name as an argument, with a space, room for quotes, and an `argv` pointer.
        _ => check.listed.check.as_str().len() + 3 + std::mem::size_of::<usize>(),
    }
}

/// Splits checks of the given lengths into consecutive runs whose command line, `fixed`
/// characters plus their own, stays within `max`. Each run holds at least one check, even one
/// that is too long by itself, which then fails as it would have unsplit.
fn chunks(fixed: usize, lengths: &[usize], max: usize) -> Vec<Range<usize>> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut used = fixed;
    for (i, &length) in lengths.iter().enumerate() {
        if i > start && used + length > max {
            parts.push(start..i);
            start = i;
            used = fixed;
        }
        used += length;
    }
    if start < lengths.len() || parts.is_empty() {
        parts.push(start..lengths.len());
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_that_fit_one_line_stay_one_run() {
        let one = |checks: usize| std::iter::once(0..checks).collect::<Vec<_>>();
        assert_eq!(chunks(10, &[5, 5, 5], 100), one(3));
        assert_eq!(chunks(10, &[], 100), one(0));
    }

    #[test]
    fn a_long_list_is_split_where_the_next_check_would_pass_the_limit() {
        assert_eq!(chunks(10, &[40, 40, 40, 40, 40], 100), [0..2, 2..4, 4..5]);
    }

    #[test]
    fn a_check_too_long_by_itself_still_runs_alone() {
        assert_eq!(chunks(10, &[5, 200, 5], 100), [0..1, 1..2, 2..3]);
    }

    #[test]
    fn oversized_unix_family_is_split_well_below_arg_max() {
        let fixed = 64;
        // 11,058 checks of ~90 bytes each (plus pointer/separator overhead) would exceed 1 MiB.
        let per_check = 90 + 3 + std::mem::size_of::<usize>();
        let lengths = vec![per_check; 11_058];
        let parts = chunks(fixed, &lengths, MAX_COMMAND_LINE);
        assert!(parts.len() > 1);
        assert_eq!(parts.iter().map(Range::len).sum::<usize>(), 11_058);
        for part in &parts {
            let total = fixed + part.len() * per_check;
            assert!(total <= MAX_COMMAND_LINE);
            assert!(total < 1_048_576);
        }
    }
}
