//! Running a family's checks: the builds they need, the immediate rerun of a failure, the
//! retries of an unreported check, the rerun of another machine's cached failure, and storing
//! and recording what the runs said.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ignite_core::ids::{CheckName, Commit, RecordId};
use ignite_core::manifest::{Adapter, Family};
use ignite_core::protocol::hub::{
    CachedResult, IncompleteReason, NewResult, ResultCost, output_tail,
};
use ignite_core::protocol::{Class, Outcome, Usage};
use ignite_core::traits::{CommandSpec, Error, Reserve, RunResult};

use super::flaky::{self, FirstTry};
use super::holds::Hold;
use super::keying::moved_inputs;
use super::units::CompileSpan;
use crate::build::repair;

use super::{
    CheckRun, Checks, Failure, Final, Keyed, OpenTree, Reported, RunOptions, TRIES, Target,
    adapters, base_env, failure, hang_limit_s, incomplete, incomplete_message, path_text, units,
};
use crate::server::Context;
use crate::supervise;

pub(super) use super::products::build_for;

impl Checks {
    /// The areas of the change in `tree`: what its branch changed since it left `staging`.
    /// Empty at the tip, and when the change cannot be read, so nothing is counted wrongly.
    pub(super) fn change_areas(&self, ctx: &Context, tree: &OpenTree) -> Vec<String> {
        let changed = super::verbs::changed_paths(self, ctx, tree).unwrap_or_default();
        super::plan::areas(&changed, &tree.graph)
    }

    /// Answers each check from its cached result or runs it, with the rerun of a failure and
    /// the retries of an incomplete run, and stores what it learns. With a fail-fast `stop`, no
    /// further command starts once a check's failure is confirmed. The landing gate's `stop` lets
    /// checks that need no build go on for a while ([`super::gate::grace::Grace`]). With
    /// an external `stop`, as in tip batches, this run only observes the flag and never raises
    /// it.
    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    pub(crate) fn execute(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        name: &str,
        items: Vec<(Keyed, Option<CachedResult>)>,
        options: &RunOptions,
        run: &mut CheckRun,
        stop: Option<Stop<'_>>,
    ) {
        let Some(family) = self.settings.manifest.families.get(name).map(|d| &d.family) else {
            return;
        };
        let train = options.class == Class::Tip && ctx.config.effective_train().is_some();
        let mut pending: Vec<Keyed> = Vec::new();
        let listed = items.len();
        // The tree's commit, read once and only when a hit needs it.
        let mut head: Option<Option<Commit>> = None;
        for (keyed, hit) in items {
            // A failure from another machine needs local confirmation.
            match hit.filter(|hit| {
                (!train || hit.key == keyed.key)
                    && (hit.outcome != Outcome::Fail || hit.machine == ctx.machine)
            }) {
                Some(hit) => {
                    if let Some(sink) = self.hits.get()
                        && let Some(commit) =
                            head.get_or_insert_with(|| ignite_git::refs::head(&tree.path).ok())
                    {
                        sink.hit(&hit, commit);
                    }
                    run.finish_cached(&keyed, family, train, options.class, hit);
                }
                None => pending.push(keyed),
            }
        }
        super::gate::drain::cached(ctx, stop.and_then(Stop::fails_fast), run);
        if pending.is_empty() {
            if listed > 0 {
                self.record(
                    ctx,
                    tree,
                    name,
                    options,
                    &Usage::default(),
                    "cached",
                    false,
                    None,
                    None,
                    Vec::new(),
                );
            }
            return;
        }
        if stopped(stop) {
            run.skipped += u32::try_from(pending.len()).unwrap_or(u32::MAX);
            return;
        }
        let pending = self.recover(ctx, tree, name, family, pending, options, run);
        if pending.is_empty() {
            return;
        }
        let direct = super::products::direct_runner(family, options, &pending);
        let runner = direct.as_ref().unwrap_or(family);
        // After the gate's first failure nothing more is built.
        if stop.is_some_and(Stop::failed)
            && !super::products::runs_without_build(ctx, tree, runner, &pending)
        {
            run.skipped += u32::try_from(pending.len()).unwrap_or(u32::MAX);
            return;
        }
        let ready = self.hold_for_commands(ctx, tree, name, runner, &pending, options, run, stop);
        let mut guard = match ready {
            Ok(guard) => guard,
            Err(error) => {
                if stopped(stop)
                    || crate::steps::current().is_some_and(|activity| activity.cancelled())
                {
                    run.skipped += u32::try_from(pending.len()).unwrap_or(u32::MAX);
                    return;
                }
                // A build check keeps the input hash it was keyed by, so that a tip round can
                // take it as failed when the build's output shows the source does not compile
                // (see `tip::work::tip_runs`).
                for keyed in &pending {
                    let failure = Failure {
                        reason: Some(IncompleteReason::BuildFailed),
                        ..incomplete(&keyed.listed.check, &error)
                    };
                    run.finish_keyed(keyed, family, train, Outcome::Incomplete, Some(failure));
                }
                return;
            }
        };
        run.ran += u32::try_from(pending.len()).unwrap_or(u32::MAX);
        // Native sweeps save each batch before starting the next. Only the remaining
        // commands need the products, even if a stop cut the sweep short.
        let mut run_batch = |batch, last: bool| {
            let mut repairs = super::holds::Repairs {
                done: false,
                products: guard.products.as_mut(),
                stop,
            };
            let attempts =
                self.attempts(ctx, tree, name, runner, batch, options, run, &mut repairs);
            let done = last || run.skipped > 0 || stopped(stop);
            if done {
                drop(guard.products.take());
            }
            self.settle(ctx, tree, family, attempts, options, run);
            self.close_journals(name, run.skipped == 0);
            !done && run.skipped == 0 && !stopped(stop)
        };
        if options.verb == "native" {
            let mut batches = super::split::native_batches(family, pending).peekable();
            while let Some(batch) = batches.next() {
                if !run_batch(batch, batches.peek().is_none()) {
                    break;
                }
            }
        } else {
            run_batch(pending, true);
        }
        drop(guard);
        self.report_full_disk(tree, run);
    }

    /// Runs `pending` until each has a verdict: a failure runs once more at once, unless the
    /// command says its result is stored ([`Reported::recorded`]), and a check
    /// left unreported runs at most [`TRIES`] times. A check the command could not build or run
    /// here and a check left unreported by a hang are incomplete at once.
    /// A confirmed failure raises a fail-fast `stop`. Once any `stop` is raised, the checks still
    /// waiting for a run are left unanswered and counted in `run.skipped`. Also returns what
    /// each check said on its first failure (see [`FirstTry`]).
    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    pub(super) fn attempts(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        name: &str,
        family: &Family,
        mut pending: Vec<Keyed>,
        options: &RunOptions,
        run: &mut CheckRun,
        repairs: &mut super::holds::Repairs<'_>,
    ) -> (Vec<Final>, BTreeMap<CheckName, FirstTry>) {
        use IncompleteReason::{BuildFailed, CannotRun};

        // A first failure, with its run's output and record.
        let mut failed: BTreeMap<CheckName, (Reported, PathBuf, Option<RecordId>)> =
            BTreeMap::new();
        let mut first_tries: BTreeMap<CheckName, FirstTry> = BTreeMap::new();
        let mut tries: BTreeMap<CheckName, u32> = BTreeMap::new();
        // What each check's runs have cost so far: an equal share of every run it was in.
        let mut costs: BTreeMap<CheckName, ResultCost> = BTreeMap::new();
        let mut finals: Vec<Final> = Vec::new();
        let stop = repairs.stop;
        while !pending.is_empty() {
            if stopped(stop) {
                run.skipped += u32::try_from(pending.len()).unwrap_or(u32::MAX);
                pending.clear();
                break;
            }
            let Some(commands) =
                self.run_family(ctx, tree, name, family, &pending, options, run, repairs)
            else {
                run.skipped += u32::try_from(pending.len()).unwrap_or(u32::MAX);
                break;
            };
            let mut again = Vec::new();
            let mut requests = pending.into_iter();
            for super::split::Command {
                count: shares,
                reported,
                output,
                record,
                unbuilt,
            } in commands
            {
                let pending = requests.by_ref().take(shares);
                if !unbuilt && super::unstarted::looks_unstarted(&reported, &output, shares) {
                    // The cause is gone by the time anyone looks, so the machine is described now.
                    let machine = super::unstarted::Machine::read(&tree.path);
                    super::unstarted::record(&output, &reported, &machine);
                }
                if unbuilt {
                    // Running it again would fail the same way: the checks wait on the build, which
                    // the round reports once, and are never held off as if they had hung.
                    let product = family.needs.first().map_or(name, String::as_str);
                    if !run.build_failures.iter().any(|(p, _)| p == product) {
                        run.build_failures
                            .push((product.to_owned(), output.output.clone()));
                    }
                    let _ = supervise::keep(&output.output);
                    for keyed in pending {
                        let cost = costs.remove(&keyed.listed.check).unwrap_or_default();
                        let failure = Failure {
                            check: keyed.listed.check.clone(),
                            outcome: Outcome::Incomplete,
                            at: None,
                            message: Some(super::BUILD_FAILED.to_owned()),
                            output: Some(output.output.display().to_string()),
                            reason: Some(IncompleteReason::BuildFailed),
                        };
                        let cost = cost.plus(ResultCost::share_of(&output.usage, shares));
                        finals.push((
                            keyed,
                            Outcome::Incomplete,
                            Some(failure),
                            None,
                            cost,
                            record,
                        ));
                    }
                    continue;
                }
                let mut judged = output.hung;
                // A signal that ended the whole command ended every check that failed in it.
                let killed = output.exit.is_none() && !output.hung;
                let failed_in_command = flaky::failed_checks(&reported);
                for mut keyed in pending {
                    let check = keyed.listed.check.clone();
                    let report = reported.iter().find(|r| r.check == check);
                    if report.is_some_and(|r| r.unkeyed) {
                        // `settle` then stores no result of the check, from this try or a later.
                        keyed.reads = super::run_reads::RunReads::Unknown { key: None };
                    }
                    let cost = {
                        let total = costs.entry(check.clone()).or_default();
                        let attempt = report
                            .and_then(|r| r.cost)
                            .unwrap_or_else(|| ResultCost::share_of(&output.usage, shares));
                        *total = total.plus(attempt);
                        *total
                    };
                    let unfinished = report
                        .is_some_and(|r| r.outcome == Outcome::Incomplete && r.reason.is_none());
                    let known = killed || output.hung || failed.contains_key(&check);
                    let stored = report.filter(|r| r.recorded && !known);
                    if let Some((report, said)) = flaky::stored(stored, failed_in_command) {
                        first_tries.insert(check.clone(), said);
                        failed.insert(check.clone(), (report, output.output.clone(), record));
                    }
                    let gave_up = match report.map(|r| (r.outcome, r.reason)) {
                        Some((Outcome::Pass, _)) => {
                            match failed.remove(&check) {
                                // A flaky check carries the failed run's output.
                                Some((_, first_output, first_record)) => {
                                    finals.push((
                                        keyed,
                                        Outcome::Flaky,
                                        None,
                                        Some(first_output),
                                        cost,
                                        first_record,
                                    ));
                                }
                                None => {
                                    finals.push((keyed, Outcome::Pass, None, None, cost, record));
                                }
                            }
                            continue;
                        }
                        // The adapter says the check flaked inside one run. That is reported as
                        // flaky and never cached, whether or not an earlier run failed.
                        Some((Outcome::Flaky, _)) => {
                            let first = failed.remove(&check);
                            let first_record = first.as_ref().map_or(record, |(_, _, r)| *r);
                            let first_output = Some(
                                first
                                    .map_or_else(|| output.output.clone(), |(_, output, _)| output),
                            );
                            judged = true;
                            finals.push((
                                keyed,
                                Outcome::Flaky,
                                None,
                                first_output,
                                cost,
                                first_record,
                            ));
                            continue;
                        }
                        Some((Outcome::Fail, _)) if failed.contains_key(&check) => {
                            let current = report.is_some_and(|r| r.harness && !r.interrupted)
                                && !killed
                                && !output.hung;
                            let (report, first_output, first_record) = failed
                                .remove(&check)
                                .unwrap_or_else(|| unreachable!("a failed check is in the map"));
                            if let Some(first) = first_tries.get_mut(&check) {
                                first.confirmed_harness =
                                    report.harness && current && !first.interrupted;
                            }
                            let failure = failure(&report, &first_output);
                            super::gate::drain::first(
                                ctx,
                                stop.and_then(Stop::fails_fast),
                                &failure,
                            );
                            finals.push((
                                keyed,
                                Outcome::Fail,
                                Some(failure),
                                Some(first_output),
                                cost,
                                first_record,
                            ));
                            judged = true;
                            continue;
                        }
                        Some((Outcome::Fail, _)) => {
                            let mut report = report.cloned().unwrap_or_else(|| unreachable!());
                            report.harness &= !output.hung;
                            first_tries.insert(
                                check.clone(),
                                FirstTry::failed(&mut report, killed, failed_in_command),
                            );
                            failed.insert(check, (report, output.output.clone(), record));
                            again.push(keyed);
                            judged = true;
                            continue;
                        }
                        Some((Outcome::Incomplete, Some(reason @ (CannotRun | BuildFailed)))) => {
                            reason
                        }
                        // A check whose last step passed before the command ended is run again
                        // alone, whatever ended the command, so it falls to the retries below.
                        _ if output.hung && !unfinished => IncompleteReason::Hung,
                        _ => {
                            judged = true;
                            let count = tries.entry(check.clone()).or_insert(0);
                            *count += 1;
                            if *count < TRIES {
                                again.push(keyed);
                                continue;
                            }
                            IncompleteReason::Unreported
                        }
                    };
                    judged = true;
                    if let Some((report, first_output, first_record)) = failed.remove(&check) {
                        // It failed on these inputs and no later run said otherwise.
                        let failure = failure(&report, &first_output);
                        finals.push((
                            keyed,
                            Outcome::Fail,
                            Some(failure),
                            Some(first_output),
                            cost,
                            first_record,
                        ));
                        continue;
                    }
                    let said = said(report, &output);
                    let failure = Failure {
                        check: check.clone(),
                        outcome: Outcome::Incomplete,
                        at: None,
                        message: Some(incomplete_message(
                            gave_up,
                            said,
                            &ctx.machine,
                            output.usage.wall_s,
                        )),
                        output: Some(output.output.display().to_string()),
                        reason: Some(gave_up),
                    };
                    finals.push((keyed, failure.outcome, Some(failure), None, cost, record));
                }
                if judged {
                    // The output of a failed, flaky or incomplete run is kept longer.
                    let _ = supervise::keep(&output.output);
                }
            }
            debug_assert!(requests.next().is_none());
            pending = again;
            super::gate::drain::complete(ctx, stop.and_then(Stop::fails_fast), &finals);
        }
        (finals, first_tries)
    }

    /// Stores passes and failures, reports flaky checks (see [`flaky::report`]) with what
    /// `first_tries` says of their failed try, and adds every outcome to `run`.
    pub(super) fn settle(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        family: &Family,
        (mut finals, first_tries): (Vec<Final>, BTreeMap<CheckName, FirstTry>),
        options: &RunOptions,
        run: &mut CheckRun,
    ) {
        let class = options.class;
        let train = class == Class::Tip && ctx.config.effective_train().is_some();
        let mut stored = Vec::new();
        let mut flaky = Vec::new();
        // A run that recorded what a test opened gives the test the hash its new list says.
        let unkeyed = self.rekey(ctx, tree, family, &mut finals);
        let moved = moved_inputs(ctx, tree, &finals);
        let areas = self.change_areas(ctx, tree);
        for (keyed, outcome, failure, output, cost, record) in finals {
            let inputs_moved = keyed.inputs.iter().any(|(path, _)| moved.contains(path));
            if inputs_moved && (outcome == Outcome::Flaky || family.machine_relative) {
                // These verdicts need the same inputs throughout the run.
                let check = &keyed.listed.check;
                let error = Error::Io("inputs changed during the run; run the check again".into());
                run.finish(check, Outcome::Incomplete, Some(incomplete(check, &error)));
                continue;
            }
            if family.harness_advisories
                && ctx.config.family_shares()
                && !family.builds
                && options.stage == ignite_core::protocol::hub::RunStage::TipBefore
                && outcome == Outcome::Fail
                && !inputs_moved
                && !unkeyed.contains(&keyed.listed.check)
                && !ctx.config.rules.is_protected(keyed.listed.check.as_str())
                && first_tries
                    .get(&keyed.listed.check)
                    .is_some_and(|f| f.confirmed_harness)
            {
                run.harness_fault(&keyed, failure);
                continue;
            }
            if let Some(id) = record
                && outcome != Outcome::Incomplete
            {
                run.records.push((keyed.listed.check.clone(), id));
            }
            match outcome {
                // A result whose inputs changed while the check ran says nothing about the
                // hash it was keyed by, so it is reported to the caller but not stored.
                Outcome::Pass | Outcome::Fail if inputs_moved => {}
                // A check whose hash does not cover what it opened says nothing about it either.
                Outcome::Pass | Outcome::Fail if unkeyed.contains(&keyed.listed.check) => {}
                Outcome::Pass | Outcome::Fail => {
                    run.note_key(&keyed.key, outcome, class);
                    stored.push(NewResult {
                        key: keyed.key.clone(),
                        outcome,
                        machine: ctx.machine.clone(),
                        // 0 when the hub has not numbered the run's record: it was queued.
                        record: record.unwrap_or(RecordId(0)),
                        output: output.as_ref().map(|o| o.display().to_string()),
                        // The hub keeps a failure's last lines, so that a machine other
                        // than this one can read why it failed.
                        tail: (outcome == Outcome::Fail)
                            .then(|| output.as_ref().and_then(|o| fs::read_to_string(o).ok()))
                            .flatten()
                            .and_then(|text| output_tail(&text)),
                        cost,
                        areas: areas.clone(),
                        stage: Some(options.stage),
                    });
                }
                Outcome::Flaky => {
                    if let Ok(commit) = self.trees.head(&tree.path) {
                        let first = first_tries.get(&keyed.key.check);
                        flaky.push(flaky::report(
                            ctx,
                            commit,
                            &keyed,
                            family,
                            output.as_deref(),
                            first.unwrap_or(&FirstTry::default()),
                            flaky::ticket_of(class, options.ticket.as_ref()),
                        ));
                    }
                }
                Outcome::Incomplete => {}
            }
            let hashed = train || family.builds || family.machine_relative;
            let check = &keyed.listed.check;
            if train && outcome == Outcome::Pass && unkeyed.contains(check) {
                // A pass without an input hash is indistinguishable from a missed run
                // during verification. Report the missing inputs so a repair can supply
                // them. The train still needs a keyed pass before promotion.
                let error = Error::Invalid("the check read inputs outside its key".into());
                run.finish(
                    check,
                    Outcome::Incomplete,
                    Some(super::invalid_entry(check, &error)),
                );
            } else if hashed && (inputs_moved || unkeyed.contains(check)) {
                // A verdict reported with its input hash must verify that hash.
                run.finish(&keyed.listed.check, outcome, failure);
            } else {
                run.finish_keyed(&keyed, family, train, outcome, failure);
            }
        }
        if let Some(pending) = &tree.pending {
            pending.hold(stored, flaky);
        } else {
            self.cache.flaky(&flaky);
            self.store_results(ctx, tree, &stored);
        }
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
    pub(super) fn run_family_built(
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
            let (reported, output, record) =
                self.run_family_once(ctx, tree, name, family, checks, options, repairs.hold());
            let targets = self.target_dirs(tree, family);
            if !repairs.done
                && !reported.iter().any(Reported::build_failed)
                && repair::retry_damaged_run(&tree.path, tree.id.as_str(), name, &targets, &output)
            {
                repairs.done = true;
                run.spend(name, &output.usage);
                let (reported, output, record) =
                    self.run_family_once(ctx, tree, name, family, checks, options, repairs.hold());
                return Some((reported, output, record, false));
            }
            return Some((reported, output, record, false));
        }
        if !repairs.ready_for_cargo(tree, name) {
            return None;
        }
        let targets = self.target_dirs(tree, family);
        if targets.iter().any(|target| repair::is_suspect(target)) {
            if !repairs.may_clear(ctx, tree, name) {
                return None;
            }
            for target in &targets {
                repair::clear_if_suspect(target);
            }
        }
        let (reported, output, record) =
            self.run_family_once(ctx, tree, name, family, checks, options, repairs.hold());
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
        let (reported, output, record) =
            self.run_family_once(ctx, tree, name, family, checks, options, repairs.hold());
        let ended = repair::mark_if_ended(&output, &targets);
        let unbuilt = !ended && build_failure(&reported, &output).is_some();
        Some((reported, output, record, unbuilt))
    }

    /// Runs the family's `run` command once for `checks` and reads what it reported, with the
    /// ID the hub gave the run's record if it took it. Callers use `run_family` (`split.rs`),
    /// which splits a run that one command line cannot hold.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn run_family_once(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        name: &str,
        family: &Family,
        checks: &[Keyed],
        options: &RunOptions,
        hold: Option<&Mutex<Hold>>,
    ) -> (Vec<Reported>, RunResult, Option<RecordId>) {
        let _running = crate::steps::during(format!("running {} checks of {name}", checks.len()));
        let journal = self.journal(ctx, name, checks);
        let journal = journal.as_deref();
        let batch = journal.map(|dir| (super::cut_off::BATCH_ENV.to_owned(), path_text(dir)));
        match family.adapter {
            Adapter::Jsonl => {
                let file = self.results_file(journal);
                let names: Vec<&CheckName> = checks.iter().map(|k| &k.listed.check).collect();
                let args = adapters::jsonl_run(family.run.as_deref().unwrap_or_default(), &names);
                let mut env = vec![(adapters::RESULTS_ENV.to_owned(), path_text(&file))];
                let (unkeyed, known) = adapters::UNKEYED_ENV;
                env.push((unkeyed.to_owned(), known.to_owned()));
                env.extend(base_env(ctx).into_iter().chain(batch));
                // The run reads the same history its listing read. The oracle adapter decides
                // from it whether an explained unsupported scenario failed before and so is a
                // harness advisory; without it, every such scenario failed every candidate.
                if let Some(path) = tree.signals.path(name) {
                    env.push(("IGNITE_STAGE_HISTORY".to_owned(), path));
                }
                let (result, record, _, _) = self.launch_recorded(
                    ctx, tree, name, family, RUN, args, &tree.path, env, options, None,
                );
                let text = fs::read_to_string(&file).unwrap_or_default();
                if journal.is_none() {
                    let _ = fs::remove_file(&file);
                }
                let reported = adapters::jsonl_command_results(&text, &result);
                (reported, result, record)
            }
            Adapter::Nextest => {
                let targets: Vec<&Target> = checks
                    .iter()
                    .filter_map(|k| k.listed.target.as_ref())
                    .collect();
                let packages = Self::selected(ctx, tree, family, &packages_for(checks));
                let exclude = self.nextest_exclude(family, &tree.graph);
                let args = adapters::nextest_run_command(
                    family.run.as_deref(),
                    &packages,
                    &exclude,
                    &targets,
                );
                let mut env = vec![(
                    adapters::NEXTEST_JSON_ENV.0.to_owned(),
                    adapters::NEXTEST_JSON_ENV.1.to_owned(),
                )];
                env.extend(self.unit_recording_env().into_iter().chain(batch));
                env.extend(timeout_env(options));
                // The tests record the repository files they open (see `run_reads`).
                let reads = self.reads_dir(journal);
                if let Some(dir) = &reads {
                    env.push((super::run_reads::READS_ENV.to_owned(), path_text(dir)));
                }
                let cwd = self.nextest_dir(tree, family);
                let (result, record, _, tests) = self
                    .launch_recorded(ctx, tree, name, family, RUN, args, &cwd, env, options, hold);
                let mut reported = nextest_reported(&result, checks);
                // Each test ran in a process of its own, so its check is charged what that
                // process cost rather than an equal share of the whole command.
                for report in &mut reported {
                    report.cost = checks
                        .iter()
                        .find(|k| k.listed.check == report.check)
                        .and_then(|k| k.listed.target.as_ref())
                        .and_then(|t| tests.get(&format!("{}::{}", t.binary_id, t.test)))
                        .copied();
                }
                if let Some(dir) = &reads {
                    self.note_run_reads(dir, name, checks, &reported);
                }
                (reported, result, record)
            }
        }
    }

    /// Runs one command of the family through the launcher, with its class in [`CLASS_ENV`] and
    /// a hang limit from its slowest pass, and records its cost. `command` is [`LIST`] or
    /// [`RUN`].
    #[allow(clippy::too_many_arguments)]
    pub(super) fn launch(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        name: &str,
        family: &Family,
        command: &str,
        args: Vec<String>,
        cwd: &Path,
        env: Vec<(String, String)>,
        options: &RunOptions,
    ) -> (RunResult, Option<CompileSpan>) {
        let (result, _, span, _) = self.launch_recorded(
            ctx, tree, name, family, command, args, cwd, env, options, None,
        );
        (result, span)
    }

    /// [`Checks::launch`], with the ID the hub gave the command's record, if it took it, and
    /// when the command's first compile started and its last one ended. `hold` is narrowed once
    /// the command's tests start.
    #[allow(clippy::too_many_arguments)]
    fn launch_recorded(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        name: &str,
        family: &Family,
        command: &str,
        args: Vec<String>,
        cwd: &Path,
        mut env: Vec<(String, String)>,
        options: &RunOptions,
        hold: Option<&Mutex<Hold>>,
    ) -> (
        RunResult,
        Option<RecordId>,
        Option<CompileSpan>,
        units::TestCosts,
    ) {
        env.push((
            CLASS_ENV.to_owned(),
            told_class(options).as_str().to_owned(),
        ));
        env.push(("IGNITE_MACHINE".to_owned(), ctx.machine.to_string()));
        env.push((super::adapters::FAMILY_ENV.to_owned(), name.to_owned()));
        env.push((supervise::HANG_ON_OUTPUT_IDLE.to_owned(), "1".to_owned()));
        env.extend(crate::trees::pack_cargo_env(&tree.path));
        env.extend(crate::build::programs::variable());
        let spec_env = env.clone();
        let slowest = self.cache.slowest_pass(name, command);
        let spec = CommandSpec {
            args,
            cwd: cwd.to_path_buf(),
            env,
            class: options.class,
            cores: cores_for(command, family, &self.settings),
            resources: if command == LIST && family.list_without_resources {
                Vec::new()
            } else {
                family.resources.clone()
            },
            grows: family.grows,
            tree: Some(tree.id.clone()),
            ticket: options.ticket.clone(),
            hang_limit_s: Some(hang_limit_s(slowest)),
            reserve: if options.class == Class::Tip && family.builds {
                Some(Reserve::TipBuild)
            } else {
                options.reserve
            },
        };
        let result = if command == RUN {
            self.run_watched(ctx, &spec, name, hold)
        } else {
            ctx.launcher.run(&spec)
        };
        // The units the command's test processes and compiles recorded, if it was set up to.
        let (units, span, tests) =
            units::env_units_file(&spec_env).map_or_default(|file| units::take(&file));
        let outcome = (result.exit == Some(0) && !result.hung).then_some(Outcome::Pass);
        if outcome.is_some() {
            self.cache.note_pass(name, command, result.usage.wall_s);
        }
        let record = self.record(
            ctx,
            tree,
            name,
            options,
            &result.usage,
            &options.verb,
            command == RUN,
            None,
            outcome.or_else(|| {
                (options.class == Class::Tip
                    && command == RUN
                    && !result.hung
                    && result.exit.is_some())
                .then_some(Outcome::Fail)
            }),
            units,
        );
        (result, record, span, tests)
    }
}

#[path = "execute_support.rs"]
mod execute_support;
pub(crate) use execute_support::Stop;
use execute_support::{
    CLASS_ENV, RUN, build_failure, cores_for, nextest_reported, said, timeout_env, told_class,
};
pub(super) use execute_support::{LIST, interrupted, packages_for, stopped};
