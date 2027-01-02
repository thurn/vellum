//! How a train round lists its generation's checks, and what it does while it lists.
//!
//! Listing every family takes many minutes after a change to the engine: a family's list can
//! need a build, and then replays every scene of every card. On release train 32 (December 23)
//! the first macOS round ran its first check 45 minutes after the cut. It listed for 35 of
//! them, the last seven and a half on one family, and then read the hub's records of the checks
//! for nine more.
//!
//! So a round lists its build families first, which needs no build. Every build check is an
//! obligation whatever the budget, so the ones without a verdict run at once, beside the rest
//! of the listing. The other checks still wait for the whole listing, because the selection
//! takes the best-valued of all of them. The families that must be listed whatever the
//! deadline and the optional ones are listed together, and the records the selection scores by
//! are read meanwhile. All of it shares the round's one tree.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;
use std::thread;

use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::Evidence;
use ignite_core::traits::Result;

use super::super::run_plan::RunPlan;
use super::super::{
    BatchTarget, BatchTree, FamilyFilter, ListingPhase, Narrowed, TipCheck, TipRun, TipSet,
    TipVerifier, cache,
};
use super::require_running;
use super::slices::settled_keys;
use crate::server::Context;

/// The generation's listing, and the build checks that ran while it was made.
pub(super) struct Discovered {
    pub listing: TipSet,
    pub early: Early,
}

/// What the build checks that ran during the listing found.
#[derive(Default)]
pub(super) struct Early {
    /// The checks that passed. A failure is left out: the round finds it at the hub and runs
    /// the check again before it holds the train, as it does any failure.
    pub passed: HashMap<ResultKey, TipRun>,
    /// Every check that ran, whatever its outcome.
    pub ran: Vec<CheckName>,
}

/// Calls `work` for the calling thread's activity, so that `ignite status` shows what it does
/// and stopping the round stops it.
fn entered<T>(activity: Option<&Arc<crate::steps::Activity>>, work: impl FnOnce() -> T) -> T {
    let _entered = activity.map(crate::steps::Activity::enter);
    work()
}

fn joined<T>(thread: thread::ScopedJoinHandle<'_, T>) -> T {
    thread
        .join()
        .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
}

impl TipVerifier {
    fn skip_failed<'a>(&'a self, filter: &'a FamilyFilter<'a>) -> FamilyFilter<'a> {
        match &self.train {
            Some(attempt) if !attempt.stopped.is_empty() => {
                FamilyFilter::Except(filter, &attempt.stopped)
            }
            _ => *filter,
        }
    }

    pub(in crate::tip) fn candidate_checks_for(
        &self,
        ctx: &Context,
        tip: &Commit,
        phase: ListingPhase,
        filter: FamilyFilter<'_>,
        urgent: bool,
    ) -> ignite_core::traits::Result<TipSet> {
        let off = self
            .fleet_notice()
            .map_or_else(BTreeSet::new, |notice| notice.off_platforms);
        self.work.candidate_checks(
            ctx,
            tip,
            phase,
            &self.displaced_catches,
            &off,
            self.skip_failed(&filter),
            urgent,
        )
    }

    /// Lists a phase in the round's tree, which other work of the round may be using. The
    /// listing must name the checks in `named`.
    fn list_train(
        &self,
        ctx: &Context,
        target: BatchTarget<'_>,
        phase: ListingPhase,
        named: &BTreeSet<CheckName>,
        filter: FamilyFilter<'_>,
    ) -> Result<TipSet> {
        let off = self
            .fleet_notice()
            .map_or_else(BTreeSet::new, |notice| notice.off_platforms);
        self.work
            .candidate_checks_at(ctx, target, phase, named, &off, self.skip_failed(&filter))
    }

    /// Lists the generation's checks, and runs its build checks meanwhile (see the module
    /// documentation). Stops listing and early builds as soon as the train lease is lost, rather
    /// than holding the tip loop until every family finishes listing.
    pub(super) fn discover_train(
        &self,
        ctx: &Context,
        base: &Commit,
        evidence: &Evidence,
    ) -> Result<Discovered> {
        let claim = self.train.as_ref().expect("claimed train").claim.clone();
        let discovered = super::watch::unless_ended(
            "listing train checks",
            |_| claim.is_lost().then_some(((), "the train lease was lost")),
            || self.discover_train_inner(ctx, base, evidence),
        )
        .map_err(|()| claim.require_held(ctx).expect_err("lost train lease"))??;
        claim.require_held(ctx)?;
        Ok(discovered)
    }

    fn discover_train_inner(
        &self,
        ctx: &Context,
        base: &Commit,
        evidence: &Evidence,
    ) -> Result<Discovered> {
        let tip = &evidence.pin.head;
        let mut listing =
            self.candidate_checks_for(ctx, tip, ListingPhase::Build, FamilyFilter::All, true)?;
        require_running()?;
        let builds = self.early_builds(ctx, base, evidence, &listing);
        // The round keeps the tree it listed the build families in, so this takes that one.
        let tree = self.work.lease_batch_tree(ctx, tip, &[], true)?;
        let target = BatchTarget {
            commit: tip,
            tree: tree.as_ref().map(BatchTree::id),
        };
        // Past the deadline nothing is selected by value, so the records are not needed (see
        // `late`).
        let deadline = self.train.as_ref().and_then(|attempt| attempt.deadline);
        let scores = !super::select::past_deadline(deadline, ctx.clock.now());
        let read_records = || {
            if scores {
                self.work.read_records(ctx, base, target);
            }
        };
        let activity = crate::steps::current();
        let activity = activity.as_ref();
        let (rest, early) = thread::scope(|scope| {
            let running =
                scope.spawn(|| entered(activity, || self.run_early_builds(ctx, target, &builds)));
            let reading = scope.spawn(|| entered(activity, read_records));
            let rest = self.list_rest(ctx, base, evidence, target);
            joined(reading);
            (rest, joined(running))
        });
        listing.append(rest?);
        // Skipping a command must never turn a missing family into a successful listing.
        for (name, failure) in &evidence.listing_failures {
            if failure.repeated {
                listing.repeated_listings.insert(name.family().to_owned());
                listing.unlisted.push(super::super::Unlisted {
                    name: name.clone(),
                    family: name.family().to_owned(),
                    message: failure.output.clone(),
                    reportable: true,
                    platforms: vec![evidence.platform],
                });
            }
        }
        Ok(Discovered { listing, early })
    }

    /// Lists what is left after the build families that can be listed here: those only another
    /// platform can list, and every other family. A timed train always lists the families that
    /// can still matter at the deadline, and the others only while there is time.
    fn list_rest(
        &self,
        ctx: &Context,
        base: &Commit,
        evidence: &Evidence,
        target: BatchTarget<'_>,
    ) -> Result<TipSet> {
        let mut listing = self.list_train(
            ctx,
            target,
            ListingPhase::PeerBuild,
            &self.displaced_catches,
            FamilyFilter::All,
        )?;
        let edited = self.edited_in_train(ctx, base, &evidence.pin.head)?;
        let named = self.named_in_train(evidence, &edited);
        let narrowed = Narrowed {
            edited: &edited,
            required: true,
        };
        let attempt = self.train.as_ref().expect("claimed train");
        let Some(deadline) = attempt
            .deadline
            .filter(|_| ctx.config.train.verify_minutes > 0)
        else {
            let filter = FamilyFilter::Edited(narrowed);
            listing.append(self.list_train(ctx, target, ListingPhase::Other, &named, filter)?);
            return Ok(listing);
        };
        let families = self.deadline_families(ctx, base, evidence);
        let (required, optional) =
            self.list_timed(ctx, target, &families, (&named, narrowed), deadline)?;
        listing.append(required);
        if let Some(optional) = optional.filter(|_| ctx.clock.now() < deadline) {
            listing.append(optional);
            return Ok(listing);
        }
        // Discovery can reveal another edited family. A partial optional listing
        // cannot prove it passed. List it without a cutoff, as in a fresh round.
        let mut missing = self.deadline_families(ctx, base, evidence);
        missing.retain(|name| !families.contains(name));
        if !missing.is_empty() {
            listing.append(self.list_train(
                ctx,
                target,
                ListingPhase::Other,
                &named,
                FamilyFilter::Required(&missing, Some(narrowed)),
            )?);
        }
        Ok(listing)
    }

    /// Lists the `required` families and the optional ones, both at once while the round has
    /// its whole budget left before the deadline. Nearer to it, the required families have the
    /// machine to themselves and the optional ones are listed after them, if there is time.
    fn list_timed(
        &self,
        ctx: &Context,
        target: BatchTarget<'_>,
        required: &BTreeSet<String>,
        (named, narrowed): (&BTreeSet<CheckName>, Narrowed<'_>),
        deadline: Timestamp,
    ) -> Result<(TipSet, Option<TipSet>)> {
        let list_required = || {
            let filter = FamilyFilter::Required(required, Some(narrowed));
            self.list_train(ctx, target, ListingPhase::Other, named, filter)
        };
        let list_optional = || {
            let filter = FamilyFilter::Optional {
                required,
                deadline,
                narrowed,
            };
            self.list_train(ctx, target, ListingPhase::Other, named, filter)
        };
        let budget = f64::from(ctx.config.train.verify_minutes) * 60.0;
        if deadline.seconds_since(ctx.clock.now()) < budget {
            let listed = list_required()?;
            let optional = (ctx.clock.now() < deadline)
                .then(list_optional)
                .transpose()?;
            return Ok((listed, optional));
        }
        let activity = crate::steps::current();
        let (listed, optional) = thread::scope(|scope| {
            let optional = scope.spawn(|| entered(activity.as_ref(), list_optional));
            (list_required(), joined(optional))
        });
        Ok((listed?, Some(optional?)))
    }

    /// The build checks of `listing` to run while the round lists the rest: those that must run
    /// here, have no verdict yet and are admitted to the hub's CPU allowance. An error leaves
    /// them all for after the listing.
    fn early_builds(
        &self,
        ctx: &Context,
        base: &Commit,
        evidence: &Evidence,
        listing: &TipSet,
    ) -> Vec<TipCheck> {
        let mut builds = TipSet {
            checks: listing.checks.clone(),
            ..TipSet::default()
        };
        let attempt = self.train.as_ref().expect("claimed train");
        builds.train_platform(ctx, evidence.platform);
        attempt.require_rechecks(&mut builds.checks);
        attempt.leave_out_switched_off(&mut builds);
        let settled = settled_keys(evidence);
        let now = ctx.clock.now();
        let held = |check: &TipCheck| self.held_off.get(&check.key).is_some_and(|at| now < *at);
        let mut checks = super::distinct_keys(builds.checks);
        checks.retain(|check| {
            check.is_build()
                && check.runnable
                && check.reuse
                && !settled.contains(&check.key)
                && !held(check)
        });
        self.admit_early(ctx, base, &evidence.pin.head, &checks)
            .unwrap_or_else(|error| {
                eprintln!("ignite: the build checks wait for the whole listing: {error}");
                Vec::new()
            })
    }

    fn admit_early(
        &self,
        ctx: &Context,
        base: &Commit,
        tip: &Commit,
        checks: &[TipCheck],
    ) -> Result<Vec<TipCheck>> {
        self.require_machine_on()?;
        let cached = cache::lookup_except(ctx, checks, &HashSet::new())?;
        let mut plan = RunPlan {
            queued: checks
                .iter()
                .zip(cached)
                .filter(|(_, hit)| hit.is_none())
                .map(|(check, _)| check)
                .collect(),
            ..RunPlan::default()
        };
        self.admit(ctx, base, tip, &mut plan)?;
        Ok(plan
            .recheck
            .into_iter()
            .chain(plan.queued)
            .cloned()
            .collect())
    }

    fn run_early_builds(
        &self,
        ctx: &Context,
        target: BatchTarget<'_>,
        builds: &[TipCheck],
    ) -> Early {
        if builds.is_empty() {
            return Early::default();
        }
        eprintln!(
            "ignite: running {} build checks while the other families are listed",
            builds.len()
        );
        let names: Vec<CheckName> = builds.iter().map(|c| c.check.clone()).collect();
        let runs = self.work.run_at(ctx, target, &names, false, true);
        let ran = runs.iter().map(|run| run.check.clone()).collect();
        // A pass for other inputs than the listing named is left for the round to settle.
        let keys: HashMap<_, _> = builds.iter().map(|c| (&c.check, &c.key)).collect();
        let passed = runs
            .into_iter()
            .filter(|run| run.outcome == Outcome::Pass)
            .filter_map(|run| {
                let key = *keys.get(&run.check)?;
                (run.input_hash.as_ref() == Some(&key.hash)).then(|| (key.clone(), run))
            })
            .collect();
        Early { passed, ran }
    }

    /// Build families are included separately by the candidate manifest.
    fn deadline_families(
        &self,
        ctx: &Context,
        base: &Commit,
        evidence: &Evidence,
    ) -> BTreeSet<String> {
        let attempt = self.train.as_ref().expect("claimed train");
        let mut families: BTreeSet<String> = attempt
            .forced_failures(evidence)
            .into_iter()
            .map(|check| check.family().to_owned())
            .collect();
        families.extend(
            evidence
                .passed
                .iter()
                .map(|key| key.check.family().to_owned()),
        );
        families.extend(
            ctx.config
                .rules
                .protected
                .iter()
                .filter_map(|entry| entry.split_once(':').map(|(family, _)| family.to_owned())),
        );
        families.extend(
            self.displaced_catches
                .iter()
                .map(|check| check.family().to_owned()),
        );
        families.extend(self.work.edited_families(ctx, base, &evidence.pin.head));
        families
    }
}

impl TipVerifier {
    pub(super) fn record_missing(
        &mut self,
        ctx: &Context,
        tip: &Commit,
        evidence: &mut Evidence,
        unlisted: &[super::super::Unlisted],
        repeated: &HashSet<String>,
        waited: bool,
    ) {
        // The train repair owns failed listings. Other input errors keep their usual reports.
        let (failed, other): (Vec<_>, Vec<_>) = unlisted
            .iter()
            .filter(|u| u.reportable)
            .cloned()
            .partition(|u| u.name.as_str().ends_with(":listing"));
        evidence.listing_failures = failed
            .into_iter()
            .map(|u| {
                (
                    u.name,
                    ignite_core::tipround::shared::train::ListingFailure {
                        output: u.message,
                        repeated: repeated.contains(&u.family),
                    },
                )
            })
            .collect();
        self.report_unlisted(ctx, tip, &other);
        self.report_still_unlisted(ctx, tip, unlisted, waited);
        evidence.listing_complete = unlisted.is_empty();
        evidence.failed_listings = if !unlisted.is_empty() && unlisted.iter().all(|u| u.reportable)
        {
            unlisted.iter().map(|u| u.name.clone()).collect()
        } else {
            Vec::new()
        };
    }
}
