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
//! 186 KB, and its command never started. So the checks are run in as many commands as keep each
//! line under a limit, one after another, and each result stays with its own command.
//!
//! Each further command costs time: near its end, the last tests of a command hold their cores
//! while the others idle, and the next command starts only then. On Linux the limit on all
//! arguments together is far higher than the limit on one, so there a `nextest` family's filter
//! is passed as several `-E` arguments, whose union cargo-nextest runs ([`filter_args`]), and
//! one command holds thousands of tests ([`MAX_NEXTEST_LINE`]). Before that, a landing ran the
//! 5,584 tests of the `ignite` family in six commands.

use std::collections::BTreeMap;
use std::ops::Range;
use std::path::PathBuf;

use ignite_core::ids::{CheckName, RecordId};
use ignite_core::manifest::{Adapter, Family, Kind};
use ignite_core::protocol::hub::ResultCost;
use ignite_core::protocol::{Class, Outcome};
use ignite_core::traits::RunResult;

use super::execute::{build_failure, interrupted};
use super::flaky::FirstTry;
use super::holds::Queued;
use super::{CheckRun, Checks, Final, Keyed, OpenTree, Reported, RunOptions, adapters};
use crate::build::repair;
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

/// The longest command line of a `nextest` family's run, whose filter [`filter_args`] divides.
/// Linux allows a quarter of the stack limit, 2 MiB of the usual 8, for the arguments and the
/// environment together.
const MAX_NEXTEST_LINE: usize = if cfg!(target_os = "linux") {
    1_000_000
} else {
    MAX_COMMAND_LINE
};

/// The `-E` arguments that select every test of `filters`, one filter expression for each test,
/// with no argument longer than [`MAX_COMMAND_LINE`].
pub(super) fn filter_args(filters: &[String]) -> Vec<String> {
    let lengths: Vec<usize> = filters.iter().map(|f| f.len() + " | ".len()).collect();
    chunks(0, &lengths, MAX_COMMAND_LINE)
        .into_iter()
        .flat_map(|part| ["-E".to_owned(), filters[part].join(" | ")])
        .collect()
}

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
    /// The target directories of the products `family` needs, in `tree`. A command that runs
    /// programs from a snapshot holds no lock on the directories they came from, so those are
    /// left out: another build may be writing there.
    pub(super) fn target_dirs(&self, tree: &OpenTree, family: &Family) -> Vec<PathBuf> {
        let mut dirs: Vec<PathBuf> = family
            .needs
            .iter()
            .filter_map(|n| self.settings.manifest.products.get(n))
            .filter(|p| family.adapter == Adapter::Nextest || p.programs.is_empty())
            .flat_map(|p| p.outputs.iter().map(|o| tree.path.join(o)))
            .collect();
        dirs.sort();
        dirs.dedup();
        dirs
    }

    /// Cancellation leaves the attempt unanswered. Keep completed passes for
    /// the next attempt, even when a signal stopped the command that reported them.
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
        repairs: &mut super::holds::Repairs<'_>,
        first_tries: &BTreeMap<CheckName, FirstTry>,
    ) -> Option<Vec<Command>> {
        let parts = command_parts(family, checks);
        let mut commands = Vec::with_capacity(parts.len());
        let mut unavailable = false;
        for part in parts {
            let count = part.len();
            let part_end = part.end;
            let built = self.run_family_built(
                ctx,
                tree,
                name,
                family,
                &checks[part],
                options,
                run,
                repairs,
            );
            let Some((reported, output, record, unbuilt)) = built else {
                break;
            };
            run.spend(name, &output.usage);
            let interrupted = interrupted(&output);
            // A command ended at its hang limit is not one of these.
            run.ended_outside |=
                interrupted && crate::supervise::ResultFile::ended_from_outside(&output.output);
            if self.ended_by_full_disk(&output) {
                return None;
            }
            if options.class == Class::Tip
                && reported.is_empty()
                && let Some(why) = super::unstarted::unavailable(&output)
            {
                eprintln!("ignite: cannot run {name} in {}: {why}", tree.id);
                unavailable = true;
                break;
            }
            commands.push(Command {
                count,
                reported,
                output,
                record,
                unbuilt,
            });
            if interrupted {
                break;
            }
            if part_end == checks.len() {
                return Some(commands);
            }
        }
        // A streaming train gate verifies both families against one final source
        // snapshot. Other JSONL runs, including preempted native sweeps, must
        // discard the command in flight and retry it as a whole. If the supervisor never
        // started, every command collected so far ran before that refusal.
        if unavailable || family.adapter == Adapter::Nextest || tree.train_grace().is_some() {
            let passes = completed_passes(checks, commands, first_tries);
            if !passes.is_empty() {
                // Use the usual read lists, input validation and gate snapshot. Keep the
                // results out of the cancelled gate even if its final test had finished.
                self.settle(
                    ctx,
                    tree,
                    family,
                    (passes, BTreeMap::new()),
                    options,
                    &mut CheckRun::default(),
                );
            }
        }
        None
    }

    /// Runs one part of a split command, recovering damaged products, and says
    /// whether the Cargo build that a cargo-nextest run starts failed, so no check ran.
    ///
    /// A cargo-nextest run builds whatever is out of date before it tests. A build ended partway
    /// in the tree is cleared up first, and a build failure that looks like damage to the tree's
    /// build products (see `crate::build::repair`) is cleared and run once more, at most once
    /// per `repairs`. The first run's time is added to `run`. `None` when the run was stopped
    /// while it waited to clear a build that other commands were reading.
    #[allow(clippy::too_many_arguments)]
    fn run_family_built(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        name: &str,
        family: &Family,
        checks: &[Keyed],
        options: &RunOptions,
        run: &mut CheckRun,
        repairs: &mut super::holds::Repairs<'_>,
    ) -> Option<(Vec<Reported>, RunResult, Option<RecordId>, bool)> {
        if family.adapter != Adapter::Nextest {
            let once = |repairs: &super::holds::Repairs<'_>| {
                let queued = repairs.queued(tree, name);
                self.run_family_once(ctx, tree, name, family, checks, options, queued.as_ref())
            };
            if !repairs.ready_for_cargo(tree, name) {
                return None;
            }
            let (reported, output, record) = once(repairs);
            let targets = self.target_dirs(tree, family);
            if !repairs.done
                && !reported.iter().any(Reported::build_failed)
                && repairs.may_repair(tree, name, &output.output)
                && repair::retry_damaged_run(&tree.path, tree.id.as_str(), name, &targets, &output)
            {
                repairs.done = true;
                run.spend(name, &output.usage);
                let (reported, output, record) = once(repairs);
                return Some((reported, output, record, false));
            }
            return Some((reported, output, record, false));
        }
        let targets = self.target_dirs(tree, family);
        let (reported, output, record) = loop {
            if !repairs.ready_for_cargo(tree, name) {
                return None;
            }
            if targets.iter().any(|target| repair::is_suspect(target)) {
                if !repairs.may_clear(ctx, tree, name) {
                    return None;
                }
                for target in &targets {
                    repair::clear_if_suspect(target);
                }
            }
            let queued = repairs.queued(tree, name);
            let queued = queued.as_ref();
            let ran = self.run_family_once(ctx, tree, name, family, checks, options, queued);
            if queued.is_some_and(Queued::damaged) {
                continue;
            }
            if queued.is_some_and(Queued::never_started) {
                return None;
            }
            break ran;
        };
        if repair::mark_if_ended(&output, &targets) {
            return Some((reported, output, record, false));
        }
        let failure = build_failure(&reported, &output);
        let Some(failure) = failure else {
            return Some((reported, output, record, false));
        };
        if !failure.damaged || repairs.done {
            return Some((reported, output, record, true));
        }
        repairs.done = true;
        run.spend(name, &output.usage);
        if !repairs.may_clear(ctx, tree, name) {
            return None;
        }
        for target in &targets {
            repair::clear_crates(target, &failure.crates);
        }
        eprintln!(
            "ignite: the build of {name}'s checks failed in {}; running them once more after \
             clearing {}",
            tree.id,
            failure.crates.join(", ")
        );
        // It holds the outputs alone since the repair, so it has no crates to lend.
        let (reported, output, record) =
            self.run_family_once(ctx, tree, name, family, checks, options, None);
        let ended = repair::mark_if_ended(&output, &targets);
        let unbuilt = !ended && build_failure(&reported, &output).is_some();
        Some((reported, output, record, unbuilt))
    }
}

/// A signal can look like a failure. Leave failures and missing reports for a fresh run.
/// The JSONL reader already marks unfinished steps incomplete. A pass after a failure
/// could be flaky and must not enter the cache.
fn completed_passes(
    checks: &[Keyed],
    commands: Vec<Command>,
    first_tries: &BTreeMap<CheckName, FirstTry>,
) -> Vec<Final> {
    let mut passes = Vec::new();
    let mut requests = checks.iter();
    for command in commands {
        let checks = requests.by_ref().take(command.count);
        for keyed in checks {
            let check = &keyed.key.check;
            let mut reports = command.reported.iter().filter(|r| &r.check == check);
            let Some(report) = reports.next() else {
                continue;
            };
            if report.outcome != Outcome::Pass
                || report.unkeyed
                || reports.next().is_some()
                || first_tries.contains_key(check)
            {
                continue;
            }
            let cost = report
                .cost
                .unwrap_or_else(|| ResultCost::share_of(&command.output.usage, command.count));
            passes.push((
                keyed.clone(),
                Outcome::Pass,
                None,
                None,
                cost,
                command.record,
            ));
        }
    }
    passes
}

/// A native sweep loses the command in flight when a landing needs its tree or the daemon
/// restarts, and keeps the results of every batch before it.
/// Bound the checks at risk even when thousands of short names fit on one line.
pub(super) const NATIVE_BATCH: usize = 256;

/// The checks one command of `family`'s native sweep runs.
///
/// An exploration can spend minutes on a single check. Regression families with similarly
/// expensive checks can opt into saving each verdict before the next command starts.
fn native_batch(family: &Family) -> usize {
    if family.kind == Kind::Exploration || family.native_per_check {
        1
    } else {
        NATIVE_BATCH
    }
}

/// Train gates use the same bound as native sweeps so a failed test
/// gets its confirmation before the next batch starts.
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
    let max = match family.adapter {
        Adapter::Nextest => MAX_NEXTEST_LINE,
        Adapter::Jsonl => MAX_COMMAND_LINE,
    };
    chunks(fixed, &lengths, max)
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

    /// Linux refuses one argument over 128 KiB, which the filter of the `ignite` family's 5,584
    /// tests is several times over.
    #[test]
    fn a_long_filter_is_several_arguments_that_together_name_every_test_once() {
        let filters: Vec<String> = (0..6_000)
            .map(|i| format!("(binary_id(=crate) & test(={}{i}))", "x".repeat(80)))
            .collect();
        let args = filter_args(&filters);
        assert!(args.len() > 2, "{} arguments", args.len());
        assert!(args.iter().all(|arg| arg.len() <= MAX_COMMAND_LINE));
        let (flags, expressions): (Vec<&String>, Vec<&String>) =
            args.iter().partition(|arg| *arg == "-E");
        assert_eq!(flags.len(), expressions.len());
        let named: Vec<&str> = expressions.iter().flat_map(|e| e.split(" | ")).collect();
        assert_eq!(named, filters);
        assert_eq!(filter_args(&filters[..1]), ["-E", filters[0].as_str()]);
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
