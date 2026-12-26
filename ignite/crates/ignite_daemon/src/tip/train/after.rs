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
//!   sweep, which reads its failure from the result cache.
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
//!   verifier, and otherwise only for the files edited since the last sweep (see `whole`).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{FoundBy, RegressionReport, ResultKey};
use ignite_core::time::{Timestamp, next_pacific_boundary};
use ignite_core::tipround::CulpritSearch;
use ignite_core::tipround::shared::Reply;
use ignite_core::tipround::shared::train::{
    Action, Operation, Phase, Pin, Response, VERDICT_BOUND_HOURS,
};
use ignite_core::traits::{Error, Result};

use super::super::coverage::{Required, Scope};
use super::super::culprit::BlameEntry;
use super::super::families::{Elsewhere, FamilyBatches, RunPhase, TRAIN_POLL};
use super::super::verify::count;
use super::super::{
    FamilyFilter, ListingPhase, Narrowed, TipCheck, TipOutcome, TipRun, TipSet, TipVerifier, meter,
    tail,
};
use super::{Selected, distinct_keys, remote, require_running, send};
use crate::server::Context;

/// How old the sweep takes the newest result of a check to be when the hub's records show none:
/// half the bound on how long a check may go without a verdict. The check then runs before
/// everything that ran more recently, and after the checks closer to the bound.
const UNRECORDED_AGE_S: f64 = VERDICT_BOUND_HOURS / 2.0 * 3600.0;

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
    /// part and is due to list it whole.
    pub(in crate::tip) fn sweep_target(&self, ctx: &Context, master: &Commit) -> Option<Selected> {
        let due = self.swept.as_ref() != Some(master) || self.whole_listing_due(ctx);
        (ctx.config.train.sweep_deferred && due).then(|| Selected {
            commit: master.clone(),
            descendant: None,
            pin: None,
            recovery: None,
            portable: false,
        })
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

    /// The head of a train that needs this platform now: one being cut, a generation this
    /// platform has not passed, or a promotion or reconciliation a verifier must carry out.
    /// `None` when no train needs it, or when the hub cannot say, so a sweep goes on. A helper
    /// that is not a canonical host is needed when the hub has a portable batch for it, which
    /// the hub has then leased to it, and the next round resumes that lease.
    pub(in crate::tip) fn train_waiting(&self, ctx: &Context) -> Option<Commit> {
        if self.canonical_platform(ctx).is_none() {
            return self.portable_candidate(ctx).map(|selected| selected.commit);
        }
        self.train_needs(ctx, |_| true)
    }

    /// The head of a train that this canonical platform must cut or verify now, or that waits for
    /// a recovery operation the hub offers this machine and `recovery` accepts.
    pub(super) fn train_needs(
        &self,
        ctx: &Context,
        recovery: impl Fn(&Operation) -> bool,
    ) -> Option<Commit> {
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
            let Some(record) = &response.status.active else {
                return Ok(None);
            };
            let head = record.pin.head.clone();
            let wanted = response.recovery.as_ref().is_some_and(&recovery)
                || record.phase == Phase::Preparing
                || self.verification_wanted(ctx, &reply, &response, true);
            Ok(wanted.then_some(head))
        };
        poll().unwrap_or_else(|error| {
            eprintln!("ignite: could not ask the hub whether a train needs this machine: {error}");
            None
        })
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
                && record
                    .exclusion_conflict
                    .as_ref()
                    .is_none_or(|c| c.head != record.pin.head)
                && !(respect_idle && self.train_idle_for(record, response, ctx.clock.now()))
        })
    }

    /// The head of a train that needs this platform, asked once a sweep has listed its checks.
    /// Listing a new `master` can build products for many minutes, and a train generation that began meanwhile waited until the first batch boundary after it.
    pub(in crate::tip) fn yield_to_train(
        &self,
        ctx: &Context,
        what: &str,
        at: &Commit,
    ) -> Option<Commit> {
        let by = self.train_waiting(ctx)?;
        eprintln!("ignite: {what} at {at} yielded after listing to the train at {by}");
        Some(by)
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

    /// Lists `master`'s checks for a deferred sweep while watching for a due train. When a
    /// scheduled boundary or poll interval elapses during a long listing build or tree wait and
    /// the hub selects a train, cancels the listing through the round's own stop and yields.
    fn list_deferred_checks(
        &mut self,
        ctx: &Context,
        master: &Commit,
        canonical: bool,
    ) -> Result<std::result::Result<TipSet, Commit>> {
        let activity = crate::steps::current();
        let done = AtomicBool::new(false);
        let own_stopped = AtomicBool::new(false);
        let yielded: Mutex<Option<Commit>> = Mutex::new(None);
        let nap = self.renew_every.min(Duration::from_millis(100));
        // Made before the listing starts. Made by the watcher's thread, it did not see a train
        // boundary that passed before that thread first ran.
        let mut schedule = TrainPollSchedule::new(ctx, canonical, TRAIN_POLL);
        let edited = self.edited_since_swept(ctx, master);
        let filter = FamilyFilter::Edited(Narrowed {
            edited: &edited,
            required: false,
        });
        let this = &*self;
        let listing = thread::scope(|scope| {
            let (done, own_stopped) = (&done, &own_stopped);
            let (yielded, activity) = (&yielded, &activity);
            let watcher = scope.spawn(move || {
                while !done.load(Ordering::SeqCst) {
                    // Unparked when the listing ends, so a short listing does not wait here.
                    thread::park_timeout(nap);
                    if done.load(Ordering::SeqCst) || !schedule.due(ctx.clock.now()) {
                        continue;
                    }
                    if let Some(by) = this.train_waiting(ctx) {
                        *yielded.lock().unwrap_or_else(PoisonError::into_inner) = Some(by);
                        if let Some(activity) = activity.as_ref()
                            && activity.stop_itself()
                        {
                            own_stopped.store(true, Ordering::SeqCst);
                        }
                        break;
                    }
                }
            });
            // A panic must end the watcher too, or the scope would wait for it forever.
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                this.candidate_checks_for(ctx, master, ListingPhase::All, filter)
            }));
            done.store(true, Ordering::SeqCst);
            watcher.thread().unpark();
            let _ = watcher.join();
            result.unwrap_or_else(|panic| std::panic::resume_unwind(panic))
        });
        if own_stopped.load(Ordering::SeqCst)
            && let Some(activity) = activity.as_ref()
        {
            activity.withdraw_own_stop();
        }
        require_running()?;
        if let Some(by) = yielded.into_inner().unwrap_or_else(PoisonError::into_inner) {
            eprintln!(
                "ignite: the deferred checks at {master} yielded while listing to the train at {by}"
            );
            return Ok(Err(by));
        }
        let listing = listing?;
        self.note_whole_listings(ctx, master, &listing);
        Ok(Ok(listing))
    }

    /// Runs this platform's checks that have no verdict at `master`, or the ones a helper
    /// sweeps (see `sweep_scope`), the longest wait for a verdict first, and files a regression for each failure (see the
    /// module documentation).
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
        let mut listing = match self.list_deferred_checks(ctx, master, platform.is_some())? {
            Ok(listing) => listing,
            Err(by) => return Ok(TipOutcome::Superseded { by }),
        };
        require_running()?;
        let host = self.host.clone();
        sweep_scope(ctx, self, platform, &mut listing);
        listing.checks = distinct_keys(std::mem::take(&mut listing.checks));
        self.record_listing(&listing);
        if let Some(by) = self.yield_to_train(ctx, "the deferred checks", master) {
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
        let mut verdicts: HashMap<ResultKey, TipRun> = HashMap::new();
        let mut unrun = 0;
        if !pending.is_empty() {
            eprintln!(
                "ignite: master is at {master}; running the {} checks without a verdict there",
                pending.len()
            );
            let (ended, runs, elsewhere) =
                self.run_families(ctx, master, &pending, RunPhase::Deferred)?;
            tally.ran = count(runs.len());
            unrun = unaccounted(&pending, &runs, &elsewhere);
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
        self.mark_swept(master, unrun, listing.partial);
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
    /// run, then the portable ones, ties by name. [`oldest_first`] orders the families and
    /// batches by their first check here.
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
        let ages = ctx.hub.verdict_ages().unwrap_or_else(|error| {
            eprintln!("ignite: could not read how long each family has waited: {error}");
            None
        });
        let measured: HashMap<&str, Timestamp> = ages
            .iter()
            .flat_map(|ages| &ages.families)
            .map(|age| (age.family.as_str(), age.newest))
            .collect();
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
