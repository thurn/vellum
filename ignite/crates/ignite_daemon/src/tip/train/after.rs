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
//!   checks the train deferred. The check that has waited longest for a verdict at some
//!   `master` runs first, so none waits past the bound (see
//!   `TipVerifier::oldest_verdicts_first`).
//! - It runs in the `tip` class on the cores train verification leaves free. Before each family
//!   and batch, once its listing is made, and each minute while a batch runs, it asks the hub
//!   whether a train needs this platform: a new cut, a generation this platform has not passed,
//!   or a promotion or reconciliation. If one does, the sweep stops there, a running batch at
//!   its next check, and the tip loop starts the train's round at once. A sweep that asked
//!   only between batches kept a new generation waiting through its whole listing and its
//!   longest batch; train 6's third generation waited 39 minutes for its first round. The next sweep at the same
//!   `master` runs only what is still without a verdict.
//! - The sweep keeps one landing tree until it ends. When a landing's replay waits for a landing
//!   tree, the sweep starts no further batch once it has finished at least one, and ends (see
//!   `Round::gives_tree_to_replay`). The next round sweeps the same `master` again.
//! - A failure files a regression ticket through the hub's ordinary regression path, with the
//!   culprit search bounded by the commits between the last `master` this platform swept to
//!   the end and the failing one. Nothing here holds, defers or reverts a train, and the next
//!   train defers the failing check unless the train carries its fix (see `select`).
//! - A check that failed at `master` in a sweep that a train preempted is filed by the next
//!   sweep, which reads its failure from the result cache. A sweep that has run its checks also
//!   asks for a waiting train before it searches for the culprits of its failures.
//! - A sweep that yields records the train, what the train needed and how many selected checks
//!   are still owed in its round (see `yields`).
//! - A `[train] helpers` machine that is not a canonical host sweeps `master`'s portable checks
//!   (those whose result key names no platform) and those of its own platform, whenever the hub
//!   has no train batch for it, and stops before its next batch once one is free. It leaves
//!   machine-relative checks, whose results belong to one machine, to the canonical host. Until
//!   December 22 it swept portable checks alone, so a family keyed to macOS waited for the
//!   canonical macOS host, which verified trains all that day and swept for under 30 minutes.
//! - Families keyed to a platform run before portable ones, which more machines can run, except
//!   that a family past half the verdict bound runs before both. Trains ran back to back on December 17:
//!   train 6 was cut 52 seconds after train 5 promoted, so the macOS host never swept, and the
//!   checks train 5 deferred waited for helpers that had nothing to run. Each machine cuts the
//!   same batches and claims each from the hub before running it (see `families`), so the
//!   canonical host and the helpers split a sweep between them. A canonical host that is
//!   also a helper sweeps the portable checks of its `families` as well as its platform's
//!   (see `sweep_scope`).
//! - A sweep counts `master` as swept only when each check it set out to run either ran here
//!   or was left to another machine that holds or answered its batch. On December 17 the hub
//!   refused every claim the helpers made at `master`. Multivac's sweep ran nothing and still
//!   counted `master` as swept, so it did not sweep that `master` again once the hub granted
//!   claims, and `client-interface` went more than a day without a verdict there.
//! - A family whose whole listing is costly is listed whole once in 12 hours by the canonical
//!   verifier, and otherwise only for the files edited since the last sweep (see `whole`). The
//!   sweep that makes the whole listing finishes at the `master` it began with, over as many
//!   rounds as trains leave it, even after `master` has moved.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::time::Duration;

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit, InputHash};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{FoundBy, RegressionReport, ResultKey};
use ignite_core::time::{Timestamp, next_pacific_boundary};
use ignite_core::tipround::shared::Reply;
use ignite_core::tipround::shared::train::{Phase, Pin, Response, VERDICT_BOUND_HOURS};
use ignite_core::tipround::{CulpritSearch, TipCandidate};
use ignite_core::traits::{Error, Result};

use super::super::coverage::{Required, Scope};
use super::super::culprit::BlameEntry;
use super::super::families::{Elsewhere, FamilyBatches, RunPhase};
use super::super::verify::count;
use super::super::{
    FamilyFilter, ListingPhase, Narrowed, TipCheck, TipOutcome, TipRun, TipSet, TipVerifier, meter,
    tail,
};
use super::select::{billions, family_costs};
use super::yields::ListYield;
use super::{Selected, distinct_keys, require_running};
use crate::server::Context;

/// How old the sweep takes the newest result of a check to be when the hub's records show none:
/// half the bound on how long a check may go without a verdict. The check then runs before
/// everything that ran more recently, and after the checks closer to the bound.
pub(super) const UNRECORDED_AGE_S: f64 = VERDICT_BOUND_HOURS / 2.0 * 3600.0;

/// How much of the cost of the overdue families may run before the family that has waited
/// longest (see [`quick_families`]). It delays that family by at most this share of the work.
const QUICK_SHARE: f64 = 0.1;

/// Decides when a deferred sweep should poll the hub for a due train while a listing, build,
/// resource wait or batch is in flight.
///
/// Polls once every `interval` on the round's clock and immediately whenever a scheduled Pacific
/// train boundary passes on a canonical host, without polling on every tick or every check.
pub(in crate::tip) struct TrainPollSchedule {
    asked: Timestamp,
    interval_s: f64,
    interval_hours: Option<u32>,
    next_boundary: Option<Timestamp>,
}

impl TrainPollSchedule {
    pub(in crate::tip) fn new(ctx: &Context, canonical: bool, interval: Duration) -> Self {
        let now = ctx.clock.now();
        let interval_hours = canonical
            .then(|| ctx.config.effective_train().map(|t| t.interval_hours))
            .flatten()
            .filter(|&hours| hours > 0 && 24_u32.is_multiple_of(hours));
        let next_boundary = interval_hours.map(|hours| next_pacific_boundary(now, hours));
        Self {
            asked: now,
            interval_s: interval.as_secs_f64(),
            interval_hours,
            next_boundary,
        }
    }

    /// Whether the sweep should ask the hub about trains at `now`, advancing its poll and
    /// boundary deadlines when it should.
    pub(in crate::tip) fn due(&mut self, now: Timestamp) -> bool {
        let boundary_due = self.next_boundary.is_some_and(|boundary| now >= boundary);
        let interval_due = now.seconds_since(self.asked) >= self.interval_s;
        if !boundary_due && !interval_due {
            return false;
        }
        self.asked = now;
        if boundary_due {
            self.next_boundary = self
                .interval_hours
                .map(|hours| next_pacific_boundary(now, hours));
        }
        true
    }
}

impl TipVerifier {
    /// A sweep of the deferred checks at `master`, when `[train] sweep_deferred` is on and this
    /// verifier has not yet swept `master` to the end, or listed a costly family there only in
    /// part and is due to list it whole. A sweep that began a whole listing at an earlier
    /// `master` goes on there first.
    pub(in crate::tip) fn sweep_target(&self, ctx: &Context, master: &Commit) -> Option<Selected> {
        if self.work.replay_waits() {
            return None;
        }
        let unfinished = self.unfinished_whole_sweep(ctx, master);
        let master = unfinished.as_ref().unwrap_or(master);
        let due = self.swept.as_ref() != Some(master) || self.whole_listing_due(ctx);
        (ctx.config.train.sweep_deferred && due)
            .then(|| TipCandidate::staging(master.clone()).into())
    }

    /// The sweep of `master`'s portable and own-platform checks on a `[train] helpers` machine that is not a
    /// canonical host, when `[train] sweep_deferred` is on and it has not swept `master` yet.
    pub(in crate::tip) fn helper_sweep_target(&self, ctx: &Context) -> Option<Selected> {
        if !ctx.config.train_helper(&self.host) || self.machine_is_off() {
            return None;
        }
        let master = ctx.git.tip(&ctx.config.repository.master).ok()?;
        self.sweep_target(ctx, &master)
    }

    /// The generation at `pin` when the hub `selected` its head for this platform. Otherwise
    /// the platform has passed it: it takes the train's portable batches while any is free (see
    /// `portable`), since the train waits on them, and sweeps `master` while the others verify.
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
            .or_else(|| self.sweep_target(ctx, master))
    }

    /// Whether the hub's answer to a poll asks this platform to verify the train's head, and
    /// nothing holds that verification: neither an exclusion that conflicted at the head nor,
    /// with `respect_idle`, a backoff after a round without progress.
    pub(super) fn verification_wanted(
        &self,
        ctx: &Context,
        reply: &Reply,
        response: &Response,
        respect_idle: bool,
    ) -> bool {
        response.status.active.as_ref().is_some_and(|record| {
            record.phase == Phase::Verifying
                && response.status.rollback.is_none()
                && reply.selected.as_ref() == Some(&record.pin.head)
                && super::held::conflict(record).is_none()
                && !(respect_idle && self.train_idle_for(record, response, ctx.clock.now()))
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
        self.metered_deferred(ctx, master, tally, |this, ctx, tally| {
            this.sweep_deferred(ctx, master, tally)
        })
    }

    /// Runs `work`, which yields to a train, and records it as a round at `at`.
    pub(super) fn metered_deferred(
        &mut self,
        ctx: &Context,
        at: &Commit,
        tally: &mut meter::Tally,
        work: impl FnOnce(&mut Self, &Context, &mut meter::Tally) -> Result<TipOutcome>,
    ) -> Result<TipOutcome> {
        // Drops any wait for a tree left over from before the round.
        self.work.take_tree_wait_s();
        self.take_yielded();
        let (meter, metered) = meter::Meter::start(ctx, self.clocks.clone());
        let outcome = work(self, &metered, tally);
        self.note_yield(at, tally, &outcome);
        self.save(ctx);
        let budgets = self.work.family_budgets();
        meter.waited_for_tree(self.work.take_tree_wait_s());
        meter::send(ctx, &meter.finish(ctx, at, tally, &budgets));
        outcome
    }

    /// Lists `master`'s checks for a deferred sweep while watching for a due train. When a
    /// scheduled boundary or poll interval elapses during a long listing build or tree wait and
    /// the hub selects a train, cancels the listing through the round's own stop and yields.
    /// Leaves out the `postponed` families.
    fn list_deferred_checks(
        &mut self,
        ctx: &Context,
        master: &Commit,
        canonical: bool,
        postponed: &BTreeSet<String>,
    ) -> Result<std::result::Result<TipSet, ListYield>> {
        let mut edited = self.edited_since_swept(ctx, master);
        for family in postponed {
            edited.entry(family.clone()).or_default();
        }
        let whole = canonical && self.lists_whole(&edited);
        if whole {
            self.begin_whole_listing(ctx, master);
        }
        let every = FamilyFilter::Edited(Narrowed {
            edited: &edited,
            required: false,
        });
        let filter = FamilyFilter::Except(&every, postponed);
        let listing = match self.list_unless_needed(ctx, canonical, !whole, || {
            self.candidate_checks_for(ctx, master, ListingPhase::All, filter, false)
        })? {
            Ok(listing) => listing,
            Err(yielded) => return Ok(Err(yielded)),
        };
        let listing = listing?;
        self.note_whole_listings(ctx, master, &listing);
        Ok(Ok(listing))
    }

    /// Runs this platform's checks that have no verdict at `master`, or the ones a helper
    /// sweeps (see `sweep_scope`), the longest wait for a verdict first, and files a regression for each failure (see the
    /// module documentation).
    #[allow(clippy::too_many_lines)]
    fn sweep_deferred(
        &mut self,
        ctx: &Context,
        master: &Commit,
        tally: &mut meter::Tally,
    ) -> Result<TipOutcome> {
        let platform = self.canonical_platform(ctx);
        if platform.is_none() && !ctx.config.train_helper(&self.host) {
            return Err(Error::Conflict(
                "this host is neither a canonical train verifier nor a train helper".into(),
            ));
        }
        let current = ctx.git.tip(&ctx.config.repository.master)?;
        if current != *master && self.unfinished_whole_sweep(ctx, &current).as_ref() != Some(master)
        {
            return Ok(TipOutcome::Superseded { by: current });
        }
        crate::steps::step(format!("running the deferred checks at master {master}"));
        // Before a sweep's first round this is the base of the train that shipped `master`.
        let earlier = self.master_at_start.replace(master.clone());
        self.listed.clear();
        self.own_outputs.clear();
        let coverage = ctx.hub.tip_coverage()?;
        let scope = Scope::new(ctx, self, master, master, &coverage)?;
        let postponed = self.postponed_listings(ctx, master);
        if !postponed.is_empty() {
            let families: Vec<&str> = postponed.iter().map(String::as_str).collect();
            eprintln!(
                "ignite: another family has waited longer for a verdict; the sweep of {master} \
                 leaves the listing of {} to its next round",
                families.join(", ")
            );
        }
        let listed = self.list_deferred_checks(ctx, master, platform.is_some(), &postponed)?;
        let mut listing = match listed {
            Ok(listing) => listing,
            Err(ListYield::Train(by)) => return Ok(TipOutcome::Superseded { by }),
            Err(ListYield::Replay) => {
                eprintln!(
                    "ignite: the deferred listing at {master} gave its landing tree to a \
                     waiting replay"
                );
                return Ok(TipOutcome::Swept {
                    ran: 0,
                    failed: Vec::new(),
                });
            }
        };
        require_running()?;
        let host = self.host.clone();
        sweep_scope(ctx, self, platform, &mut listing);
        listing.checks = distinct_keys(std::mem::take(&mut listing.checks));
        self.record_listing(&listing);
        if let Some(by) = self.train_waiting(ctx) {
            return Ok(TipOutcome::Superseded { by });
        }
        let Required { checks, cached, .. } = scope.required(
            ctx,
            listing.checks,
            listing.unlisted,
            &listing.defer_platforms,
        )?;
        let mut pending = Vec::new();
        let mut failed_before = Vec::new();
        // The scope marks a portable check runnable only on its family's owner (see
        // `Scope::this_round`), but `sweep_scope` kept the ones this host sweeps.
        let runnable = |check: &TipCheck| match platform {
            Some(_) => check.runnable || helps(ctx, &host, check),
            None => runs_on(ctx, &host, &check.family),
        };
        for (check, hit) in checks.iter().zip(&cached) {
            if !runnable(check) || !check.reuse {
                continue;
            }
            match hit.as_ref().map(|hit| hit.outcome) {
                None | Some(Outcome::Incomplete) => pending.push(check),
                Some(Outcome::Fail) => failed_before.push(check),
                Some(_) => {}
            }
        }
        tally.cached = count(checks.len() - pending.len());
        self.oldest_verdicts_first(ctx, master, &mut pending);
        let mut verdicts = HashMap::new();
        let mut unrun = 0;
        if !pending.is_empty() {
            eprintln!(
                "ignite: master is at {master}; running the {} checks without a verdict there",
                pending.len()
            );
            let (ended, runs, elsewhere) =
                self.run_families(ctx, master, &pending, RunPhase::Deferred)?;
            tally.ran = count(runs.len());
            if ended.is_some() {
                tally.budget.get_or_insert_default().unrun =
                    super::super::split::unrun(pending.iter(), &runs, &elsewhere);
            }
            unrun = unaccounted(&pending, &runs, &elsewhere);
            self.own_outputs
                .extend(runs.iter().filter_map(|run| run.output.clone()));
            verdicts = keyed(&pending, runs);
            self.note_incomplete(ctx, master, &checks, &verdicts, false);
            if let Some(by) = ended {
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
        // The culprit search can hold the machine for many minutes. The next sweep reads these
        // failures from the result cache and searches for their culprits then.
        if !failed.is_empty() {
            if let Some(by) = self.train_waiting(ctx) {
                return Ok(TipOutcome::Superseded { by });
            }
            if self.work.replay_waits() {
                return Ok(TipOutcome::Swept {
                    ran: tally.ran,
                    failed: Vec::new(),
                });
            }
        }
        let names: Vec<CheckName> = failed.iter().map(|check| check.check.clone()).collect();
        self.file_deferred_failures(ctx, (earlier.as_ref(), master), &failed, &verdicts)?;
        if postponed.is_empty() || unrun > 0 {
            self.mark_swept(master, unrun, listing.partial);
        } else {
            self.note_others_swept(ctx, master);
        }
        Ok(TipOutcome::Swept {
            ran: tally.ran,
            failed: names,
        })
    }

    /// Records `master` as swept to the end when none of its checks went `unrun`. A check whose
    /// batch the hub refused or could not answer for, and that no other machine holds, has no
    /// verdict yet, so the next round sweeps `master` again for it.
    /// The families in `partial` were listed only in part, so `master` is not swept for them.
    fn mark_swept(&mut self, master: &Commit, unrun: usize, partial: BTreeSet<String>) {
        if unrun == 0 {
            let previous = self.swept.replace(master.clone());
            self.whole.swept(previous.as_ref(), partial);
            return;
        }
        eprintln!(
            "ignite: {unrun} deferred checks at {master} were not run here or claimed \
             elsewhere; the next round sweeps master again"
        );
    }

    /// Orders `checks` for the sweep: first those that have waited more than half the verdict
    /// bound, the longest wait first, then those keyed to a platform, which only its machines can
    /// run, then the portable ones, ties by name. The cheapest overdue families go before all of
    /// these (see [`quick_families`]). [`oldest_first`] orders the families and batches by their
    /// first check here.
    ///
    /// A check's wait starts at its newest result, at any input hash, or at its family's oldest
    /// verdict as the hub last measured it for the bound, whichever is later. The bound counts a
    /// cached result that a promoted `master` reused as a verdict at that promotion, so a check
    /// can be hours from the bound though it last ran a day ago. On December 24 the 290,000
    /// `script` checks, reused by a train promoted that morning, sorted before `oracle` for that
    /// reason, and families keyed to macOS ran before both however recent their verdicts were.
    /// Trains ended the sweeps before `oracle`, which went over 24 hours without a verdict.
    ///
    /// A check with no recorded result counts as [`UNRECORDED_AGE_S`] old. It has none when it
    /// is new, and also when the hub did not answer for its family's records. Until December 23
    /// such a check sorted before every other, and its whole family with it. One sweep that day
    /// put 327,200 `client-interface` checks first for the sake of 40 new ones. On another
    /// machine the read of that family's records timed out in most long sweeps, so the family
    /// ran first in those. Trains ended those sweeps before `client-test`, which went over 24
    /// hours without a verdict.
    fn oldest_verdicts_first(&self, ctx: &Context, master: &Commit, checks: &mut [&TipCheck]) {
        checks.sort_by(|a, b| a.check.cmp(&b.check));
        if checks.is_empty() {
            return;
        }
        let scores = self.score(ctx, master, master, checks);
        let measured = measured_verdicts(ctx);
        let half_bound = ctx.clock.now().plus_seconds(-UNRECORDED_AGE_S);
        let has_history: HashSet<&str> = scores
            .iter()
            .flat_map(|scores| &scores.scoring.checks)
            .filter(|record| record.last_result.is_some())
            .map(|record| record.check.family())
            .collect();
        checks.sort_by_cached_key(|check| {
            let since = match scores
                .as_ref()
                .and_then(|scores| scores.record(&check.check)?.last_result)
            {
                Some(newest) => measured
                    .get(check.family.as_str())
                    .map_or(newest, |&verdict| newest.max(verdict)),
                // When the hub timed out answering for a family's history, fall back to the
                // hub's measured verdict age for that family so an overdue family still runs
                // first instead of being demoted behind recent families.
                None if !has_history.contains(check.family.as_str()) => measured
                    .get(check.family.as_str())
                    .copied()
                    .unwrap_or(half_bound),
                None => half_bound,
            };
            let turn = match check.key.platform {
                _ if since < half_bound => 0,
                Some(_) => 1,
                None => 2,
            };
            (turn, since)
        });
        // `measured` and `half_bound` decide what is overdue exactly as the sort above did.
        if let Some(scores) = &scores {
            let overdue = |check: &TipCheck| {
                measured
                    .get(check.family.as_str())
                    .is_some_and(|since| *since < half_bound)
            };
            let families = family_costs(scores);
            let claim = ctx.config.tip.claim_seconds;
            let quick = quick_families(
                checks
                    .iter()
                    .filter(|check| overdue(check))
                    .map(|check| {
                        let cost = billions(scores, check, &families, claim);
                        (check.family.as_str(), cost)
                    }),
            );
            checks.sort_by_key(|check| !quick.contains(check.family.as_str()));
        }
    }

    /// Files a regression for each of `failed`, searching the commits after the last `master`
    /// this platform swept to the end. Before its first complete sweep, the search starts at
    /// `earlier`, the `master` its previous round started at, and with neither an ancestor of
    /// `master` the failure is filed without a search. A family that later sweeps listed only in
    /// part is searched from the last `master` swept whole for it.
    fn file_deferred_failures(
        &mut self,
        ctx: &Context,
        (earlier, master): (Option<&Commit>, &Commit),
        failed: &[&TipCheck],
        verdicts: &HashMap<ResultKey, TipRun>,
    ) -> Result<()> {
        let mut by_good: BTreeMap<Option<Commit>, Vec<&TipCheck>> = BTreeMap::new();
        for &check in failed {
            let good = self
                .whole
                .last_swept(&check.family, self.swept.as_ref().or(earlier))
                .filter(|good| {
                    *good != master && ctx.git.is_ancestor(good, master).unwrap_or(false)
                });
            by_good.entry(good.cloned()).or_default().push(check);
        }
        for (good, failed) in by_good {
            match good {
                Some(good) => self.search_deferred(ctx, (&good, master), &failed, verdicts)?,
                None => self.file_unsearched(ctx, master, &failed, verdicts)?,
            }
        }
        Ok(())
    }

    /// Searches the commits after `good`, up to `master`, for what broke each of `failed`.
    fn search_deferred(
        &mut self,
        ctx: &Context,
        (good, master): (&Commit, &Commit),
        failed: &[&TipCheck],
        verdicts: &HashMap<ResultKey, TipRun>,
    ) -> Result<()> {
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
        self.blame_failed(ctx, good, master, &HashSet::new(), &entries, true)?;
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
                .map_or_default(|output| tail(output, &self.own_outputs));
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

/// Keeps the checks of `listing` that `verifier`'s sweep runs, and marks them runnable here: a
/// helper's portable checks and its own platform's checks that are not machine-relative, or a
/// canonical host's own platform's checks. A canonical host that is also a `[train] helpers`
/// machine keeps the portable checks of its `families` as well.
/// cygnus is the canonical Linux host, but trains give every portable family to macOS, so its
/// sweeps listed none of them, and `script` went 60 hours without a verdict at `master` while
/// cygnus sat idle.
///
/// The listing marks a portable check runnable only on its family's owner, and the sweep cuts
/// its batches from the runnable checks alone (see `record_listing`). On December 18 cygnus's
/// sweeps at `master` set out to run 285,000 portable checks, cut no batch from them, and ran
/// nothing, so `client-interface` went more than a day without a verdict there. Checks switched
/// off are marked too, because every machine cuts its batches over them and must cut the same
/// batches to claim them from the hub.
fn sweep_scope(ctx: &Context, verifier: &TipVerifier, platform: Option<Os>, listing: &mut TipSet) {
    let host = verifier.host.as_str();
    let Some(platform) = platform else {
        listing.helper_only(verifier.local_platform(ctx));
        for check in listing.checks.iter_mut().chain(listing.off.iter_mut()) {
            // The listing already says whether this machine can run a check of its platform.
            check.runnable = (check.key.platform.is_none() || check.runnable)
                && runs_on(ctx, host, &check.family);
        }
        return;
    };
    let mut helped = Vec::new();
    for list in [&mut listing.checks, &mut listing.off] {
        let (mut ours, rest): (Vec<TipCheck>, Vec<TipCheck>) = std::mem::take(list)
            .into_iter()
            .partition(|check| helps(ctx, host, check));
        for check in &mut ours {
            check.runnable = true;
        }
        *list = rest;
        helped.push(ours);
    }
    listing.train_platform(ctx, platform);
    let mut helped = helped.into_iter();
    listing.checks.extend(helped.next().into_iter().flatten());
    listing.off.extend(helped.next().into_iter().flatten());
}

/// Whether `check` is a portable check that `host` sweeps as a `[train] helpers` machine.
fn helps(ctx: &Context, host: &str, check: &TipCheck) -> bool {
    check.key.platform.is_none()
        && ctx.config.train_helper(host)
        && runs_on(ctx, host, &check.family)
}

/// Each family's oldest verdict, as the hub last measured it for the verdict bound.
pub(super) fn measured_verdicts(ctx: &Context) -> HashMap<String, Timestamp> {
    let ages = ctx.hub.verdict_ages().unwrap_or_else(|error| {
        eprintln!("ignite: could not read how long each family has waited: {error}");
        None
    });
    ages.into_iter()
        .flat_map(|ages| ages.families)
        .map(|age| (age.family, age.newest))
        .collect()
}

/// Whether `host`'s `families` list, if it has one, names `family`. A helper takes a train's
/// portable batches by the same list (see `portable`). Its `tip_families` list, which leaves
/// portable families to the canonical hosts in ordinary tip rounds, is not consulted: until
/// December 18 it kept cygnus from sweeping `client-interface` and `script`, whose train batches
/// it ran.
pub(super) fn runs_on(ctx: &Context, host: &str, family: &str) -> bool {
    ctx.config.machine(host).is_none_or(|machine| {
        machine
            .families
            .as_ref()
            .is_none_or(|list| list.iter().any(|f| f == family))
    })
}

/// The run of each check of `pending` by its result key. A verdict for other inputs than the
/// check was listed with is left out.
fn keyed(pending: &[&TipCheck], runs: Vec<TipRun>) -> HashMap<ResultKey, TipRun> {
    let by_name: HashMap<&CheckName, &TipCheck> =
        pending.iter().map(|check| (&check.check, *check)).collect();
    runs.into_iter()
        .filter_map(|run| {
            let check = by_name.get(&run.check)?;
            let same = |hash: &InputHash| *hash == check.key.hash;
            (run.outcome == Outcome::Incomplete || run.input_hash.as_ref().is_none_or(same))
                .then(|| (check.key.clone(), run))
        })
        .collect()
}

/// How many of `pending` neither ran here (`runs`) nor were left to another machine that holds
/// or answered their batch (`elsewhere`).
fn unaccounted(pending: &[&TipCheck], runs: &[TipRun], elsewhere: &Elsewhere) -> usize {
    let accounted: HashSet<&CheckName> = runs
        .iter()
        .map(|run| &run.check)
        .chain(elsewhere.values().flatten())
        .collect();
    pending
        .iter()
        .filter(|check| !accounted.contains(&check.check))
        .count()
}

/// The families that a sweep runs before the family that has waited longest: the cheapest of
/// `overdue` (each overdue check's family and cost) that together cost at most
/// [`QUICK_SHARE`] of them all.
///
/// On December 30, 2026 the sweeps of three machines spent their time on `oracle` (139,532
/// checks) and `client-interface` (452,566), whose verdicts were an hour or two older than those
/// of `client-corpus-coverage` (43), `client-test` (1,903) and `rust` (10,211). Trains ended
/// each sweep before it reached the three small families, and all five went over 24 hours
/// without a verdict.
fn quick_families<'a>(overdue: impl Iterator<Item = (&'a str, f64)>) -> HashSet<&'a str> {
    let mut costs: BTreeMap<&str, f64> = BTreeMap::new();
    for (family, cost) in overdue {
        *costs.entry(family).or_default() += cost;
    }
    let mut room = costs.values().sum::<f64>() * QUICK_SHARE;
    let mut cheapest: Vec<(&str, f64)> = costs.into_iter().collect();
    cheapest.sort_by(|a, b| a.1.total_cmp(&b.1));
    cheapest
        .into_iter()
        .take_while(|(_, cost)| {
            room -= cost;
            room >= 0.0
        })
        .map(|(family, _)| family)
        .collect()
}

/// Puts the families, and each family's batches, in the order of their first check in
/// `to_run`, which the sweep sorted (see [`TipVerifier::oldest_verdicts_first`]).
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
        let oldest = batches.iter().map(|(_, names)| first(names)).min();
        oldest.unwrap_or(usize::MAX)
    });
}
