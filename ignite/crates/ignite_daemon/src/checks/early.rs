//! The landing gate runs its lint checks beside its listing.
//!
//! Listing some families needs large builds, such as a test program that names its own tests. The
//! gate used to finish all of that before it ran any check. In the 48 hours to 10:40 PM Pacific on
//! December 24, 2026, 26 of 124 landings refused by their gate failed Clippy or a type check, which
//! need none of those builds. They ran for 406 minutes, 139 of them listing.
//!
//! A family whose manifest entry says `early = true` is now listed and run while the others are
//! listed. When one of its checks fails, the listing and the builds it waits for are ended
//! (`steps/leave.rs`), nothing more is listed or run, and the landing is refused once every other
//! early family has finished, so that one refusal names every lint failure. A fault that the
//! listing finds refuses the landing at once, as before, with the lint failures known by then.
//! Checks that passed early are done for this gate.
//!
//! The two parts share the cores that one of them may hold (`sched/ledger/beside.rs`).
//!
//! Only a landing's gate does this. `ignite check` reports every failure, so it has nothing to end.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ignite_core::manifest::Family;
use ignite_core::protocol::hub::RunStage;
use ignite_core::protocol::{Class, Outcome};
use ignite_core::traits::Reserve;

use super::execute::Stop;
use super::gate::{GateRun, drain};
use super::prepare::{Cold, on_threads};
use super::prepass::{FastDone, PrepassContext};
use super::time_lines::Stopwatch;
use super::{CheckRun, Checks, OpenTree, RunOptions};
use crate::server::Context;
use crate::steps::leave;

/// What one part of the gate found, and when it ended.
type Part = (Result<FastDone, Box<GateRun>>, ignite_core::time::Timestamp);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Lints,
    Listing,
}

/// Only a family that the landing's gate runs whatever its budget can start early.
pub(super) fn starts_early(
    name: &str,
    family: &Family,
    options: &RunOptions,
    cold: Cold<'_>,
    changed: &[String],
) -> bool {
    family.early
        && options.class == Class::Land
        && options.stage == RunStage::Gate
        && options.verb != "check"
        && family.always_for(changed)
        && !cold(name, family)
}

/// What `run` cost, without what it found: the work of a part that was ended says nothing about
/// the change.
fn costs(run: &mut CheckRun) -> CheckRun {
    CheckRun {
        builds: std::mem::take(&mut run.builds),
        build_spans: std::mem::take(&mut run.build_spans),
        listings: std::mem::take(&mut run.listings),
        listings_kept: run.listings_kept,
        slow_steps: std::mem::take(&mut run.slow_steps),
        wall_s: run.wall_s,
        spent: std::mem::take(&mut run.spent),
        ..CheckRun::default()
    }
}

/// What lint checks that were ended cost, and the verdicts they had reached.
fn verdicts(mut run: CheckRun) -> CheckRun {
    let mut kept = costs(&mut run);
    kept.ran = run.ran;
    kept.from_cache = run.from_cache;
    kept.records = run.records;
    kept.input_hashes = run.input_hashes;
    kept.passed_keys = run.passed_keys;
    kept.verified_inputs = run.verified_inputs;
    kept.failed_keys = run.failed_keys;
    let known = |outcome: Outcome| outcome != Outcome::Incomplete;
    kept.failures = run.failures;
    kept.failures.retain(|failure| known(failure.outcome));
    kept.outcomes = run.outcomes;
    kept.outcomes.retain(|(_, outcome)| known(*outcome));
    kept
}

impl Checks {
    /// Lists `families`, in a landing's gate with the checks of the early ones run beside it, and
    /// says which checks have run. See the module documentation.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn list_beside_lints(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        families: &[(&str, &Family)],
        options: &RunOptions,
        cold: Cold<'_>,
        shared: &PrepassContext<'_>,
        run: &mut CheckRun,
    ) -> Result<FastDone, Box<GateRun>> {
        let (lints, rest): (Vec<_>, Vec<_>) = families
            .iter()
            .copied()
            .partition(|(name, f)| starts_early(name, f, options, cold, shared.changes.paths));
        if lints.is_empty() || rest.is_empty() {
            return self
                .list_group(ctx, tree, families, options, cold, shared, run)
                .map(FastDone::listed);
        }
        // Raised when the other part has found a fault.
        let (lints_left, listing_left) = (leave::Leave::default(), leave::Leave::default());
        let part = |side: Side, own: &mut CheckRun| -> Part {
            let (ends, other, reserve) = match side {
                Side::Lints => (&lints_left, &listing_left, Reserve::LandingLint),
                Side::Listing => (&listing_left, &lints_left, Reserve::LandingListing),
            };
            let _left = leave::enter(std::slice::from_ref(ends));
            let ctx = &drain::ending(ctx, ends);
            let options = &RunOptions {
                reserve: Some(reserve),
                ..options.clone()
            };
            let found = match side {
                Side::Lints => {
                    let stop = Some(Stop::external(ends));
                    self.run_fast_prepass(ctx, tree, &lints, &rest, options, shared, stop, own)
                }
                Side::Listing => self
                    .list_group(ctx, tree, &rest, options, cold, shared, own)
                    .map(FastDone::listed),
            };
            if found.is_err() && !raised(ends) && !tree.halted() {
                other.store(true, Ordering::SeqCst);
            }
            (found, ctx.clock.now())
        };
        let started = Stopwatch::start(ctx);
        let mut parts = on_threads(vec![Side::Lints, Side::Listing], part).into_iter();
        let mut next = || parts.next().expect("both parts of the gate returned");
        let ((lints, lints_ended), mut lint_run) = next();
        let ((listing, listing_ended), mut listing_run) = next();
        // The two overlap, so the `took` line counts the time of both once: as linting until the
        // lint checks are done, and as listing after that.
        lint_run.stages.clear();
        listing_run.stages.clear();
        run.stages.push(started.ended("linting", lints_ended));
        if listing_ended > lints_ended {
            run.stages
                .push(Stopwatch::at(lints_ended).ended("listing", listing_ended));
        }
        match (lints, listing) {
            // A fault ended both parts, so each keeps what it found.
            (lints, listing) if tree.halted() => {
                let mut finished = BTreeSet::new();
                for (part, mut found) in [(lints, lint_run), (listing, listing_run)] {
                    match part {
                        Ok(done) => finished.extend(done.finished),
                        Err(mut ended) => {
                            finished.append(&mut ended.finished);
                            found = std::mem::take(&mut ended.run);
                            found.stages.clear();
                        }
                    }
                    run.absorb(found);
                }
                Err(Box::new(GateRun {
                    run: std::mem::take(run),
                    scoped: shared.scoped.to_vec(),
                    carried: shared.carried.to_vec(),
                    finished,
                    ..GateRun::default()
                }))
            }
            (Ok(lints), Ok(listing)) => {
                run.absorb(lint_run);
                run.absorb(listing_run);
                Ok(lints.and(listing))
            }
            // The listing found a fault, which may have ended the lint checks.
            (lints, Err(mut failed)) if lints.is_ok() || raised(&lints_left) => {
                match lints {
                    Ok(lints) => failed.finished.extend(lints.finished),
                    Err(mut ended) => {
                        failed.finished.append(&mut ended.finished);
                        lint_run = std::mem::take(&mut ended.run);
                    }
                }
                run.absorb(verdicts(lint_run));
                failed.run.stages.clear();
                run.absorb(std::mem::take(&mut failed.run));
                failed.run = std::mem::take(run);
                Err(failed)
            }
            (Err(mut failed), listing) => {
                if let Err(mut ended) = listing {
                    listing_run = std::mem::take(&mut ended.run);
                }
                failed.run.stages.clear();
                run.absorb(std::mem::take(&mut failed.run));
                run.absorb(costs(&mut listing_run));
                failed.run = std::mem::take(run);
                Err(failed)
            }
            (Ok(_), Err(_)) => unreachable!("a fault of the listing alone is handled above"),
        }
    }
}

fn raised(flag: &Arc<AtomicBool>) -> bool {
    flag.load(Ordering::SeqCst)
}
