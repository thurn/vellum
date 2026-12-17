//! The checks a train deferred, run after `master` moves (see "Deferred checks after
//! promotion" in `docs/ignite.md`).
//!
//! A train generation requires only its forced checks and the best-valued others that fit in
//! `[train] verify_minutes`, and defers every other listed check (see `select`). With
//! `[train] sweep_deferred`, each canonical verifier then sweeps the shipped `master` whenever
//! no train needs its platform: after a promotion, while a repair is being written, and while
//! other platforms finish a generation this one has passed.
//!
//! - The sweep lists the checks at `master` as a train would and runs every one of this
//!   platform's checks with no verdict at its exact key there. After a promotion those are the
//!   checks the train deferred. The check whose newest result, at any input hash, is oldest
//!   runs first, as the tip budget's six-hour staleness rule (`ignite_core::tipround::STALE_S`)
//!   would have run it first, so no check goes long without a verdict at some `master`.
//! - It runs in the `tip` class on the cores train verification leaves free. Before each family
//!   and batch it asks the hub whether a train needs this platform: a new cut, a generation this
//!   platform has not passed, or a promotion or reconciliation. If one does, the sweep stops
//!   there and the tip loop starts the train's round at once. The next sweep at the same
//!   `master` runs only what is still without a verdict.
//! - A failure files a regression ticket through the hub's ordinary regression path, with the
//!   culprit search bounded by the commits between the last `master` this platform swept to
//!   the end and the failing one. Nothing here holds, defers or reverts a train, and the next
//!   train defers the failing check unless the train carries its fix (see `select`).
//! - A check that failed at `master` in a sweep that a train preempted is filed by the next
//!   sweep, which reads its failure from the result cache.

use std::collections::{HashMap, HashSet};

use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{FoundBy, RegressionReport, ResultKey};
use ignite_core::tipround::CulpritSearch;
use ignite_core::tipround::shared::train::{Action, Phase, Pin};
use ignite_core::traits::{Error, Result};

use super::super::coverage::{Required, Scope};
use super::super::culprit::BlameEntry;
use super::super::families::{FamilyBatches, RunPhase};
use super::super::verify::count;
use super::super::{ListingPhase, TipCheck, TipOutcome, TipRun, TipVerifier, meter, tail};
use super::{Selected, distinct_keys, remote, require_running, send};
use crate::server::Context;

impl TipVerifier {
    /// A sweep of the deferred checks at `master`, when `[train] sweep_deferred` is on and this
    /// verifier has not yet swept `master` to the end.
    pub(in crate::tip) fn sweep_target(&self, ctx: &Context, master: &Commit) -> Option<Selected> {
        (ctx.config.train.sweep_deferred && self.swept.as_ref() != Some(master)).then(|| Selected {
            commit: master.clone(),
            descendant: None,
            pin: None,
            recovery: None,
            portable: false,
            green: false,
        })
    }

    /// The generation at `pin` when the hub `selected` its head for this platform. Otherwise
    /// the platform has passed it: it takes the train's portable batches while any is free (see
    /// `portable`), since the train waits on them, then runs the build checks of the newest
    /// `staging` tip for `green` (see `green`), and sweeps `master` while the others verify.
    pub(in crate::tip) fn verify_or_sweep(
        &self,
        ctx: &Context,
        selected: Option<Commit>,
        pin: &Pin,
        master: &Commit,
    ) -> Option<Selected> {
        selected
            .filter(|head| *head == pin.head)
            .map(|_| Selected::train(pin.clone(), None))
            .or_else(|| self.portable_candidate(ctx))
            .or_else(|| self.green_or_sweep(ctx, master))
    }

    /// The head of a train that needs this platform now: one being cut, a generation this
    /// platform has not passed, or a promotion or reconciliation a verifier must carry out.
    /// `None` when no train needs it, or when the hub cannot say, so a sweep goes on.
    pub(in crate::tip) fn train_waiting(&self, ctx: &Context) -> Option<Commit> {
        let platform = self.canonical_platform(ctx)?;
        let poll = || -> Result<Option<Commit>> {
            let repository = &ctx.config.repository;
            let master = ctx.git.tip(&repository.master)?;
            let staging = ctx.git.tip(&repository.staging)?;
            if !ctx.git.is_ancestor(&master, &staging)? {
                // `staging` lost the shipped `master`: the train must recover first.
                return Ok(Some(staging));
            }
            let history = if master == staging {
                Vec::new()
            } else {
                self.work.candidate_history(ctx, &master, &staging)?
            };
            let (reply, response) = send(
                ctx,
                Action::Poll {
                    platform,
                    master,
                    staging,
                    history,
                    remote: remote(ctx)?,
                },
            )?;
            let Some(record) = response.status.active else {
                return Ok(None);
            };
            let head = record.pin.head;
            let wanted = response.recovery.is_some()
                || record.phase == Phase::Preparing
                || (record.phase == Phase::Verifying
                    && response.status.rollback.is_none()
                    && reply.selected.as_ref() == Some(&head));
            Ok(wanted.then_some(head))
        };
        poll().unwrap_or_else(|error| {
            eprintln!("ignite: the deferred sweep could not ask the hub about trains: {error}");
            None
        })
    }

    /// [`TipVerifier::sweep_deferred`], recorded as a round at `master` as every tip round is,
    /// so the time and cores it used are counted.
    pub(in crate::tip) fn metered_sweep(
        &mut self,
        ctx: &Context,
        master: &Commit,
        tally: &mut meter::Tally,
    ) -> Result<TipOutcome> {
        // Drops any wait for a tree left over from before the round.
        self.work.take_tree_wait_s();
        let (meter, metered) = meter::Meter::start(ctx, self.clocks.clone());
        let outcome = self.sweep_deferred(&metered, master, tally);
        self.save(ctx);
        let budgets = self.work.family_budgets();
        meter.waited_for_tree(self.work.take_tree_wait_s());
        meter::send(ctx, &meter.finish(ctx, master, tally, &budgets));
        outcome
    }

    /// Runs this platform's checks that have no verdict at `master`, oldest newest result
    /// first, and files a regression for each failure (see the module documentation).
    fn sweep_deferred(
        &mut self,
        ctx: &Context,
        master: &Commit,
        tally: &mut meter::Tally,
    ) -> Result<TipOutcome> {
        let platform = self
            .canonical_platform(ctx)
            .ok_or_else(|| Error::Conflict("this host is not a canonical train verifier".into()))?;
        let current = ctx.git.tip(&ctx.config.repository.master)?;
        if current != *master {
            return Ok(TipOutcome::Superseded { by: current });
        }
        crate::steps::step(format!("running the deferred checks at master {master}"));
        // Before a sweep's first round this is the base of the train that shipped `master`.
        let earlier = self.master_at_start.replace(master.clone());
        self.listed.clear();
        self.own_outputs.clear();
        let coverage = ctx.hub.tip_coverage()?;
        let scope = Scope::new(ctx, self, master, master, &coverage)?;
        let mut listing = self.candidate_checks(ctx, master, ListingPhase::All)?;
        require_running()?;
        listing.train_platform(ctx, platform);
        listing.checks = distinct_keys(std::mem::take(&mut listing.checks));
        self.record_listing(&listing);
        let Required { checks, cached, .. } = scope.required(
            ctx,
            listing.checks,
            listing.unlisted,
            &listing.defer_platforms,
        )?;
        let mut pending = Vec::new();
        let mut failed_before = Vec::new();
        for (check, hit) in checks.iter().zip(&cached) {
            if !check.runnable || !check.reuse {
                continue;
            }
            match hit.as_ref().map(|hit| hit.outcome) {
                None | Some(Outcome::Incomplete) => pending.push(check),
                Some(Outcome::Fail) => failed_before.push(check),
                Some(_) => {}
            }
        }
        tally.cached = count(checks.len() - pending.len());
        self.oldest_results_first(ctx, master, &mut pending);
        let mut verdicts: HashMap<ResultKey, TipRun> = HashMap::new();
        if !pending.is_empty() {
            eprintln!(
                "ignite: master is at {master}; running the {} checks without a verdict there",
                pending.len()
            );
            let (ended, runs, _) = self.run_families(ctx, master, &pending, RunPhase::Deferred)?;
            tally.ran = count(runs.len());
            let by_name: HashMap<&CheckName, &TipCheck> =
                pending.iter().map(|check| (&check.check, *check)).collect();
            for run in runs {
                self.own_outputs.extend(run.output.clone());
                if let Some(check) = by_name.get(&run.check)
                    && (run.outcome == Outcome::Incomplete
                        || run
                            .input_hash
                            .as_ref()
                            .is_none_or(|hash| *hash == check.key.hash))
                {
                    verdicts.insert(check.key.clone(), run);
                }
            }
            self.note_incomplete(ctx, master, &checks, &verdicts, false);
            if let Some(by) = ended {
                eprintln!("ignite: the deferred checks at {master} yielded to {by}");
                return Ok(TipOutcome::Superseded { by });
            }
        }
        let failed: Vec<&TipCheck> = pending
            .iter()
            .copied()
            .filter(|check| {
                verdicts
                    .get(&check.key)
                    .is_some_and(|run| run.outcome == Outcome::Fail)
            })
            .chain(failed_before)
            .collect();
        let names: Vec<CheckName> = failed.iter().map(|check| check.check.clone()).collect();
        self.file_deferred_failures(ctx, (earlier.as_ref(), master), &failed, &verdicts)?;
        self.swept = Some(master.clone());
        Ok(TipOutcome::Swept {
            ran: tally.ran,
            failed: names,
        })
    }

    /// Orders `checks` by when each one's newest result was stored, at any input hash, oldest
    /// and never first, ties by name. Without the hub's records they stay in name order.
    fn oldest_results_first(&self, ctx: &Context, master: &Commit, checks: &mut [&TipCheck]) {
        checks.sort_by(|a, b| a.check.cmp(&b.check));
        if checks.is_empty() {
            return;
        }
        let Some(scores) = self.score(ctx, master, master, checks) else {
            return;
        };
        let newest = |check: &TipCheck| scores.record(&check.check).and_then(|r| r.last_result);
        checks.sort_by_key(|check| newest(check));
    }

    /// Files a regression for each of `failed`, searching the commits after the last `master`
    /// this platform swept to the end. Before its first complete sweep, the search starts at
    /// `earlier`, the `master` its previous round started at, and with neither an ancestor of
    /// `master` the failure is filed without a search.
    fn file_deferred_failures(
        &mut self,
        ctx: &Context,
        (earlier, master): (Option<&Commit>, &Commit),
        failed: &[&TipCheck],
        verdicts: &HashMap<ResultKey, TipRun>,
    ) -> Result<()> {
        if failed.is_empty() {
            return Ok(());
        }
        let good =
            self.swept.as_ref().or(earlier).filter(|good| {
                *good != master && ctx.git.is_ancestor(good, master).unwrap_or(false)
            });
        let Some(good) = good.cloned() else {
            return self.file_unsearched(ctx, master, failed, verdicts);
        };
        let entries: Vec<BlameEntry<'_>> = failed
            .iter()
            .map(|check| BlameEntry {
                check,
                prior: None,
                output: verdicts
                    .get(&check.key)
                    .and_then(|run| run.output.as_deref()),
                allow_revert: false,
                replayed_only: false,
            })
            .collect();
        self.blame_failed(ctx, &good, master, &HashSet::new(), &entries, true)?;
        Ok(())
    }

    /// Files a regression for each of `failed` that has none open, with no culprit search.
    fn file_unsearched(
        &mut self,
        ctx: &Context,
        master: &Commit,
        failed: &[&TipCheck],
        verdicts: &HashMap<ResultKey, TipRun>,
    ) -> Result<()> {
        let open: HashSet<CheckName> = ctx
            .hub
            .open_regressions()?
            .into_iter()
            .filter(|regression| !regression.retiring)
            .map(|regression| regression.check)
            .collect();
        for check in failed {
            if open.contains(&check.check) || self.reported.contains(&check.key) {
                continue;
            }
            let output = verdicts
                .get(&check.key)
                .and_then(|run| run.output.as_deref())
                .map(|output| tail(output, &self.own_outputs))
                .unwrap_or_default();
            let report = RegressionReport {
                check: check.check.clone(),
                first_bad: master.clone(),
                last_good: master.clone(),
                caused_by: None,
                output,
                suspects: Vec::new(),
                platform: check.key.platform,
                search: Some(CulpritSearch::NotRun {
                    why: "No earlier `master` that this verifier swept bounds the search, so \
                          the range of landings that may have broken the check is unknown."
                        .into(),
                }),
                found_by: FoundBy::TipVerification,
                detected_at: Some(master.clone()),
            };
            match ctx.hub.regression(&report) {
                Ok(_) => {
                    self.reported.insert(check.key.clone());
                }
                Err(error) => eprintln!(
                    "ignite: regression of {} at {master} not reported: {error}",
                    check.check
                ),
            }
        }
        Ok(())
    }
}

/// Puts the families, and each family's batches, in the order of their first check in
/// `to_run`, which the sweep sorted oldest newest result first.
pub(in crate::tip) fn oldest_first(queue: &mut [FamilyBatches], to_run: &[&TipCheck]) {
    let rank: HashMap<&CheckName, usize> = to_run
        .iter()
        .enumerate()
        .map(|(i, check)| (&check.check, i))
        .collect();
    let first = |names: &[CheckName]| {
        names
            .iter()
            .filter_map(|name| rank.get(name).copied())
            .min()
            .unwrap_or(usize::MAX)
    };
    for (_, batches) in queue.iter_mut() {
        batches.sort_by_cached_key(|(_, names)| first(names));
    }
    queue.sort_by_cached_key(|(_, batches)| {
        batches
            .iter()
            .map(|(_, names)| first(names))
            .min()
            .unwrap_or(usize::MAX)
    });
}
