//! [`LandGate`] implementation over the daemon's [`Checks`] runner.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit, Handle, TicketId};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{CheckFix, IncompleteReason, RunStage, Verdict, VerdictKey};
use ignite_core::time::Timestamp;
use ignite_core::traits::Result;

use super::output::{absent_from_tree, build_failure_text, failure_text, family_fault, unfinished};
use super::{CheckVerdict, GateTree, LandGate};
use crate::checks::reach;
use crate::checks::{
    Carried, CheckRun, Checks, Excused, GateHistory, GateRun, OpenTree, Prepared, RunOptions,
    Stopwatch,
};
use crate::land::both_sides::Sides;
use crate::land::stale::{ActiveReads, ReadPaths};
use crate::server::Context;

/// [`LandGate`] over the check runner.
pub struct ChecksGate {
    pub checks: Arc<Checks>,
}

/// Keeps, of a replay's checks of the `whole` families in `prepared`, those that `sides` leaves
/// to run again, and every check `checks` names.
fn narrow(
    runner: &Checks,
    ctx: &Context,
    open: &OpenTree,
    sides: &Sides,
    prepared: &mut [Prepared],
    checks: &[CheckName],
    whole: &[&str],
) {
    let command_files = |family: &str| runner.command_files(ctx, family);
    let triggers = runner
        .families()
        .filter(|(name, family)| !family.builds && whole.contains(name))
        .map(|(name, family)| (name, family.replayed_gate_inputs(&sides.change)))
        .collect();
    sides.narrow(command_files, &triggers, open, prepared, checks, whole);
    runner.narrow_replay_packages(ctx, open, sides, prepared, checks, whole);
}

/// Whether a replay with these `sides` may run a check of `family` that is not in `skip`. The
/// answer is no only when the family's newest listing shows it, and then the family is neither
/// listed nor built for (see `checks/replay_selection.rs`).
fn replays_some(
    runner: &Checks,
    ctx: &Context,
    open: &OpenTree,
    sides: &Sides,
    family: &str,
    skip: &HashSet<CheckName>,
    options: &RunOptions,
) -> bool {
    let Some(mut listed) = runner.replay_listing(ctx, open, family, sides) else {
        return true;
    };
    let one = std::slice::from_mut(&mut listed);
    narrow(runner, ctx, open, sides, one, &[], &[family]);
    let some = listed
        .keyed
        .iter()
        .any(|keyed| !skip.contains(&keyed.listed.check));
    if !some {
        runner.record_unselected_replay(ctx, open, family, options);
    }
    some
}

/// Publish only the known inputs of the checks selected for this replay. A long listing can end
/// on a tip that already changed their inputs, before the watcher gets its next look at them.
fn obsolete(ctx: &Context, scope: &ActiveReads<'_>, prepared: &[Prepared]) -> bool {
    for keyed in prepared.iter().flat_map(|listed| &listed.keyed) {
        scope.add_check(reach::known_keyed_inputs(keyed));
    }
    scope.obsolete(ctx)
}

/// The platform a check's result holds for and the paths its key hashes.
type Read = (Option<Os>, Vec<String>);

/// What every check in `prepared` reads.
fn keyed_inputs(prepared: &[Prepared]) -> Vec<(CheckName, Read)> {
    let keyed = prepared.iter().flat_map(|listed| &listed.keyed);
    keyed
        .map(|keyed| {
            let inputs = keyed.inputs.iter().map(|(path, _)| path.clone()).collect();
            (keyed.listed.check.clone(), (keyed.key.platform, inputs))
        })
        .collect()
}

impl ChecksGate {
    /// Runs checks outside the gate and records their span under `phase`.
    fn apart<T>(
        &self,
        ctx: &Context,
        tree: &GateTree,
        options: &RunOptions,
        phase: &'static str,
        run: impl FnOnce() -> T,
    ) -> T {
        let _covered = crate::steps::uncovered::covered();
        let started = Stopwatch::start(ctx);
        let ran = run();
        self.checks
            .record_apart(ctx, &tree.tree, options, phase, started);
        ran
    }

    /// [`LandGate::run_checks_and_families`], adding what the listed checks read to `reads`.
    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    fn run_noting_reads(
        &self,
        ctx: &Context,
        tree: &GateTree,
        checks: &[CheckName],
        whole: &[String],
        both: Option<&Sides>,
        skip: &HashSet<CheckName>,
        options: &RunOptions,
        reads: Option<&ReadPaths>,
    ) -> Vec<CheckVerdict> {
        let checks: Vec<CheckName> = checks
            .iter()
            .filter(|check| !skip.contains(*check))
            .cloned()
            .collect();
        let requested: HashSet<&str> = checks
            .iter()
            .map(CheckName::family)
            .chain(whole.iter().map(String::as_str))
            .collect();
        if requested.is_empty() {
            return Vec::new();
        }
        let started = Stopwatch::start(ctx);
        // Only the families rechecked on this pass need Cargo metadata. The tree still
        // supplies its current manifests and inputs, including when staging has moved.
        let (runner, mut open) =
            match self
                .checks
                .open_scoped(ctx, &tree.tree, RunStage::TipBefore, Some(&requested))
            {
                Ok(opened) => opened,
                Err(error) => {
                    // A tree whose crate graph cannot be read, such as one whose replay left a
                    // `Cargo.toml` with a duplicate key, gives every check this reason, so the
                    // refusal says what to fix instead of only that the check did not complete.
                    let reason = format!("tree {} could not be read: {error}", tree.tree);
                    return checks
                        .iter()
                        .map(|check| unfinished(check, reason.clone()))
                        .collect();
                }
            };
        self.checks
            .reuse_discovery(options.ticket.as_ref(), &mut open);
        // Named checks run by themselves are compared with `staging`, which may not have them
        // yet. Those are not listed, built or run.
        let comparison = reads.is_none() && both.is_none();
        let mut absent = BTreeSet::new();
        if comparison {
            absent = runner.lacking(ctx, &open, &checks, options);
        }
        let mut checks = checks;
        checks.retain(|check| !absent.contains(check));
        // A family the tree's manifests do not declare for this machine is left out, as
        // `run_family` leaves it.
        let whole: Vec<&str> = whole
            .iter()
            .map(String::as_str)
            .filter(|family| runner.families().any(|(name, _)| name == *family))
            .collect();
        let mut whole = whole;
        if let Some(sides) = both {
            whole.retain(|family| {
                checks.iter().any(|check| check.family() == *family)
                    || replays_some(&runner, ctx, &open, sides, family, skip, options)
            });
        }
        let mut families: Vec<&str> = checks.iter().map(CheckName::family).collect();
        families.extend(&whole);
        families.sort_unstable();
        families.dedup();
        let scopes = runner.named_scopes(&open, &checks, &whole);
        if reads.is_none() && both.is_none() && whole.is_empty() {
            runner.select_named_tests(&mut open, &checks, &scopes);
        }
        // Families that share no build go from their listing to their results on their own.
        let ran = runner.apart(&families, |families, run| {
            let mut prepared = runner.prepare_scoped(ctx, &open, families, &scopes, options, run);
            let unlisted = if comparison {
                runner.unlisted_by(&prepared, &checks)
            } else {
                BTreeSet::new()
            };
            if let Some(sides) = both {
                narrow(&runner, ctx, &open, sides, &mut prepared, &checks, &whole);
            }
            for listed in &mut prepared {
                listed.keep(
                    |check| {
                        !skip.contains(check)
                            && (checks.contains(check) || whole.contains(&check.family()))
                    },
                    run,
                );
            }
            let scope = reads.map(ReadPaths::scope);
            if scope
                .as_ref()
                .is_some_and(|scope| obsolete(ctx, scope, &prepared))
            {
                return (Vec::new(), 0, unlisted);
            }
            let keyed_checks = keyed_inputs(&prepared);
            runner.run_prepared(ctx, &open, prepared, options, run);
            // The parts run at once, so each check is timed from their common start.
            (
                keyed_checks,
                (started.seconds(ctx) * 1000.0) as u64,
                unlisted,
            )
        });
        let mut run = CheckRun::default();
        let mut keyed_checks = BTreeMap::new();
        let mut took = BTreeMap::new();
        for ((keyed, took_ms, unlisted), own) in ran {
            absent.extend(unlisted);
            took.extend(own.outcomes.iter().map(|(c, _)| (c.clone(), took_ms)));
            keyed_checks.extend(keyed);
            run.absorb(own);
        }
        let mut verdicts: Vec<CheckVerdict> = run
            .outcomes
            .iter()
            .map(|(check, outcome)| {
                let (platform, mut inputs) = keyed_checks.remove(check).unwrap_or_default();
                let verified = run.verified_inputs.get(check);
                if matches!(outcome, Outcome::Pass | Outcome::Fail) {
                    // Use what the final key hashed, including reads learned during the run.
                    inputs = verified.map_or_else(Vec::new, |evidence| {
                        evidence
                            .paths
                            .iter()
                            .map(|(path, _)| path.clone())
                            .collect()
                    });
                }
                let failure = run.failures.iter().find(|failure| failure.check == *check);
                let build_failed = failure
                    .is_some_and(|failure| failure.reason == Some(IncompleteReason::BuildFailed));
                CheckVerdict {
                    check: check.clone(),
                    outcome: *outcome,
                    absent: false,
                    failed_key: run
                        .failed_keys
                        .iter()
                        .find(|key| &key.check == check)
                        .cloned(),
                    platform,
                    inputs,
                    comparison_patterns: verified
                        .and_then(|evidence| evidence.comparison_patterns.clone()),
                    output: match failure {
                        // The check's own output only says that a build failed; the build's
                        // output says what does not compile.
                        Some(_) if build_failed => build_failure_text(&run),
                        // The per-check message contains every diagnostic. The command
                        // log can include unrelated packages from the same batch.
                        Some(failure) if self.package_check(check) => {
                            failure.message.clone().unwrap_or_default()
                        }
                        Some(failure) => failure_text(failure),
                        None => String::new(),
                    },
                    build_failed,
                    compile_errors: if build_failed {
                        super::super::build_errors::of_run(&run, failure, &tree.path)
                    } else {
                        BTreeSet::new()
                    },
                    seen_at: None,
                    took_ms: took.get(check).copied().unwrap_or(0),
                }
            })
            .collect();
        verdicts.extend(absent.iter().map(absent_from_tree));
        for check in &checks {
            if absent.contains(check) || verdicts.iter().any(|verdict| verdict.check == *check) {
                continue;
            }
            if let Some(reason) = family_fault(&run, check.family()) {
                verdicts.push(unfinished(check, reason));
            }
        }
        // A whole family that gave no verdict at all, because its listing or the build its
        // listing needs failed, answers as `<family>:*`.
        for family in whole {
            if verdicts
                .iter()
                .any(|verdict| verdict.check.family() == family)
            {
                continue;
            }
            let check = CheckName::new(format!("{family}:*"));
            if let (Some(reason), Ok(check)) = (family_fault(&run, family), check) {
                verdicts.push(unfinished(&check, reason));
            }
        }
        verdicts
    }
}

impl LandGate for ChecksGate {
    fn compiler(&self, path: &Path) -> Result<Option<String>> {
        self.checks.compiler_of(path)
    }

    fn share_history(&self, ticket: &TicketId, history: &Arc<GateHistory>) {
        self.checks.share_landing_history(ticket, history);
    }

    fn gate_history(
        &self,
        options: &RunOptions,
        failed: &[CheckName],
        baseline: &[CheckName],
    ) -> Vec<CheckName> {
        self.checks
            .cache()
            .operation(
                options.ticket.as_ref(),
                options.session.as_ref(),
                failed,
                baseline,
            )
            .map_or_default(|op| op.failures.into_iter().collect())
    }

    fn run(
        &self,
        ctx: &Context,
        tree: &GateTree,
        options: &RunOptions,
        carried: Option<&Carried>,
        excused: &Excused,
    ) -> GateRun {
        self.checks
            .gate_carrying(ctx, &tree.tree, options, carried, excused)
    }

    fn run_with_history(
        &self,
        ctx: &Context,
        tree: &GateTree,
        options: &RunOptions,
        carried: Option<&Carried>,
        excused: &Excused,
        preparation: crate::checks::GatePreparation<'_>,
    ) -> GateRun {
        self.checks.gate_carrying_with_history(
            ctx,
            &tree.tree,
            options,
            carried,
            excused,
            preparation,
        )
    }

    fn verify_held(
        &self,
        ctx: &Context,
        tree: &GateTree,
        checks: &[CheckName],
        retire_families: &[String],
        options: &RunOptions,
        reads: Option<&ReadPaths>,
    ) -> CheckRun {
        let scope = reads.map(ReadPaths::scope);
        let obsolete = |prepared: &[Prepared]| {
            scope
                .as_ref()
                .is_some_and(|scope| obsolete(ctx, scope, prepared))
        };
        self.apart(ctx, tree, options, "held", || {
            self.checks
                .verify_held(ctx, &tree.tree, checks, retire_families, options, &obsolete)
        })
    }

    fn package_check(&self, check: &CheckName) -> bool {
        self.checks.package_check(check)
    }

    fn may_rekey(&self, ctx: &Context, check: &CheckName, landed: &[String]) -> bool {
        self.checks.may_rekey(ctx, check, landed, false)
    }

    fn comparison_may_rekey(&self, ctx: &Context, check: &CheckName, landed: &[String]) -> bool {
        self.checks.may_rekey(ctx, check, landed, true)
    }

    fn began(&self, handle: &Handle) -> Option<Timestamp> {
        self.checks.handle_began(handle)
    }

    fn recheck(
        &self,
        ctx: &Context,
        tree: &GateTree,
        checks: &[CheckName],
        options: &RunOptions,
    ) -> CheckRun {
        self.apart(ctx, tree, options, "recheck", || {
            self.checks.run_in_scope(ctx, &tree.tree, checks, options)
        })
    }

    fn recheck_early_prepass(
        &self,
        ctx: &Context,
        tree: &GateTree,
        options: &RunOptions,
        already: &[CheckName],
        excused: &Excused,
    ) -> CheckRun {
        self.apart(ctx, tree, options, "recheck", || {
            self.checks
                .run_early_for_recheck(ctx, &tree.tree, options, already, excused)
        })
    }

    fn recheck_cheap_prepass(
        &self,
        ctx: &Context,
        tree: &GateTree,
        options: &RunOptions,
        already: &[CheckName],
        excused: &Excused,
    ) -> CheckRun {
        self.apart(ctx, tree, options, "recheck", || {
            self.checks
                .run_fast_prepass_after_failure(ctx, &tree.tree, options, already, excused)
        })
    }

    fn tip_unknown(&self, checks: &[CheckName], options: &RunOptions) {
        self.checks
            .cache()
            .mark_tip_unknown(options.session.as_ref(), checks);
    }

    fn verdict(&self, ctx: &Context, key: &VerdictKey) -> Option<Verdict> {
        crate::checks::find_verdict(ctx, &self.checks, key)
    }

    fn fixes(&self, check: &CheckName) -> Vec<CheckFix> {
        self.checks.fix_outcomes(check.as_str()).unwrap_or_default()
    }

    fn remember(
        &self,
        ctx: &Context,
        tree: &GateTree,
        key: VerdictKey,
        head: Commit,
        gated: &GateRun,
    ) -> Result<()> {
        let (runner, path) = self
            .checks
            .open_settings(ctx, &tree.tree, RunStage::TipBefore)?;
        crate::checks::store_verdict(ctx, &runner, &path, gated, key, head)
    }

    fn run_checks(
        &self,
        ctx: &Context,
        tree: &GateTree,
        checks: &[CheckName],
        options: &RunOptions,
    ) -> Vec<CheckVerdict> {
        self.run_checks_and_families(ctx, tree, checks, &[], None, options)
    }

    fn build_families(&self) -> BTreeMap<String, Vec<String>> {
        self.checks
            .families()
            .filter(|(_, family)| family.builds)
            .map(|(name, family)| (name.to_owned(), family.needs.clone()))
            .collect()
    }

    fn replayed_gate_families(&self, changed: &[String]) -> Vec<String> {
        self.checks
            .families()
            .filter(|(_, family)| !family.replayed_gate_inputs(changed).is_empty())
            .map(|(name, _)| name.to_owned())
            .collect()
    }

    fn family_products(&self, families: &[String]) -> Vec<String> {
        let mut products: Vec<String> = self
            .checks
            .families()
            .filter(|(name, _)| families.iter().any(|f| f == name))
            .flat_map(|(_, family)| family.needs.iter().cloned())
            .collect();
        products.sort();
        products.dedup();
        products
    }

    fn run_checks_and_families(
        &self,
        ctx: &Context,
        tree: &GateTree,
        checks: &[CheckName],
        whole: &[String],
        both: Option<&Sides>,
        options: &RunOptions,
    ) -> Vec<CheckVerdict> {
        let empty = HashSet::new();
        self.apart(ctx, tree, options, "baseline", || {
            self.run_noting_reads(ctx, tree, checks, whole, both, &empty, options, None)
        })
    }

    fn run_replay(
        &self,
        ctx: &Context,
        tree: &GateTree,
        checks: &[CheckName],
        whole: &[String],
        sides: &Sides,
        skip: &HashSet<CheckName>,
        options: &RunOptions,
        reads: &ReadPaths,
    ) -> Vec<CheckVerdict> {
        self.apart(ctx, tree, options, "replay", || {
            self.run_noting_reads(
                ctx,
                tree,
                checks,
                whole,
                Some(sides),
                skip,
                options,
                Some(reads),
            )
        })
    }

    fn run_family(
        &self,
        ctx: &Context,
        tree: &GateTree,
        family: &str,
        options: &RunOptions,
        history: &Arc<GateHistory>,
    ) -> CheckRun {
        self.apart(ctx, tree, options, "release", || {
            let mut run = CheckRun::default();
            let requested = HashSet::from([family]);
            let (runner, mut open) = match self.checks.open_scoped(
                ctx,
                &tree.tree,
                RunStage::TipBefore,
                Some(&requested),
            ) {
                Ok(opened) => opened,
                Err(error) => {
                    run.incomplete_families
                        .push((format!("tree {}: {error}", tree.tree), PathBuf::new()));
                    return run;
                }
            };
            // The family is looked up in the tree's manifests, which a landing may change.
            if !runner.families().any(|(name, _)| name == family) {
                run.incomplete_families
                    .push((format!("no check family {family}"), PathBuf::new()));
                return run;
            }
            open.share_history(history);
            let mut prepared = runner.prepare(ctx, &open, &[family], options, &mut run);
            for listed in &mut prepared {
                listed.keep(|_| true, &mut run);
            }
            runner.run_prepared(ctx, &open, prepared, options, &mut run);
            run
        })
    }
}
