//! A gate that fails on checks which already fail at the tip the landing was rebased onto
//! (see "Landing" in `docs/ignite.md`).
//!
//! On 2026-11-19 a landing that changed one check manifest was refused for about 28 findings of
//! `source:check-inputs` that an earlier landing had introduced. The gate left a check out as
//! known to fail only once tip verification had filed its regression ticket, so between a fault
//! landing and that ticket, every landing whose change touched the check's inputs failed on it,
//! and the session rightly would not fix another ticket's fault.
//!
//! Now, when every fault of a gate is a check failure that its rerun confirmed, the landing
//! asks whether each of those checks also fails at the tip it was rebased onto. It runs them in
//! a landing tree checked out at that tip, each from the result cache where that tip's input
//! hash has a result. Each check that fails there too is filed with the hub as a regression at
//! once. The historical culprit search runs separately. When every failure fails at the tip
//! too, the gate runs again with those checks left out as known to fail, and the checks that
//! already passed come from the cache. A check that passes at the tip or whose regression
//! could not be filed refuses the landing.
//!
//! A landing by verdict gates on its base, which may be older than the tip. A check that fails
//! there too is not this change's fault, but it may be fixed at the tip, so nothing is filed.
//! The gate runs again without it, and the landing runs it on the replayed commit before the
//! push (see [`Landing::leave_to_replay`]). A check that is incomplete there goes the same way
//! (see [`Landing::leave_incomplete`]). When the hub records every failure as a regression
//! whose fix landed between that base and the tip, the landing skips the comparison at the
//! base, which would build the base in a landing tree only to find the failures there (see
//! [`Landing::fixed_since_base`]). The same applies when the base was the tip and `staging` moved
//! during the comparison, touching an input of a check that failed.
//!
//! The landing builds the base only when the hub cannot say what the checks do there: an open
//! regression holds one, or another landing compares it at the same commit (see
//! `super::comparison`).
//!
//! A check that fails at the tip counts as known to fail even when its failure in the landing
//! says something else, such as more findings: the adapters report no list of findings that
//! could be compared.

use std::collections::{BTreeMap, BTreeSet};

use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{
    BaselineFailure, BaselineResolution, FoundBy, LandingRegression, RegressionReport, ResultKey,
};
use ignite_core::tipround::CulpritSearch;
use ignite_core::traits::Error;

use super::both_sides::Sides;
use super::build_errors::{Builds, LeftBuilds};
use super::by_verdict::in_tree::TREE_WAIT_S;
use super::comparison::left_out_as_known;
use super::env::{CheckVerdict, GateTree};
use super::evidence;
use super::older_base::{note_older_base, on_older_base};
use super::passes::Passed;
use super::possibly_fixed::{Doubted, may_have_fixed};
use super::set_aside::SetAside;
use super::turn::Turns;
use super::{Landing, Rebased, short};
use crate::checks::{Carried, Excused, GateHistory, GateRun, RunOptions, UnfiledRegression};
use crate::server::Context;
use crate::steps;

/// Returned by [`Landing::gate_pass`] when `staging` advanced and touched an input of a check
/// that failed at `pass.rebased.onto`. `partial` keeps every unaffected passing family from the
/// gate run so the next pass carries them over instead of restarting from scratch.
/// [`Landing::ended_gate`] returns it too, for a gate ended for a tip that `staging` has left.
pub(super) struct MovedTip {
    pub tip: Commit,
    pub partial: Box<GateRun>,
    /// When `staging` moved and why that ends the gate, after "staging moved to <tip>".
    pub cause: &'static str,
}

/// What one pass of a landing gates, and where.
pub(super) struct Pass<'a> {
    pub repair: Option<&'a ignite_core::protocol::hub::TrainRepairTarget>,
    /// The name the landing leases landing trees under.
    pub holder: &'a str,
    pub tree: &'a GateTree,
    /// `tree` is a landing tree this landing holds, which may be checked out at the tip for a
    /// moment when no other landing tree is free. A ticket tree may not: it holds the branch.
    pub borrowable: bool,
    pub rebased: &'a Rebased,
    pub options: &'a RunOptions,
    pub carried: Option<&'a Carried>,
    /// The last gate of this landing that passed, whose verdicts `carried` carries over.
    pub earlier: Option<&'a Passed>,
    /// `rebased.onto` is the tip, so a check failing there too is filed as a regression and
    /// left out. A landing by verdict gates on its base, which may be older than the tip and
    /// even than `master`: a check failing there may be fixed at the tip, so it is not filed,
    /// and the landing runs it on the replay instead (see [`Landing::leave_to_replay`]).
    pub onto_tip: bool,
    /// The landing replays its change onto the tip after this gate, so it can run a check there
    /// that this gate could not judge (see [`Landing::leave_to_replay`]).
    pub replays: bool,
    /// The checks whose open regressions the landing ticket holds. One that fails at the base
    /// too is not this change's fault: it is left out as known to fail, and the ticket stays
    /// open for it (see [`own_failing_at_base`]).
    pub own: &'a BTreeSet<CheckName>,
    /// The landing's turns. A gate that does not pass ends the turn it ran in, so that no other
    /// landing waits while the failures are compared with the tip (see `super::turn`).
    pub turns: Option<&'a Turns>,
    /// Where the gate notes the checks it sets aside because `staging` moved before they could be
    /// filed, for a landing whose next pass judges them (see `super::set_aside`).
    pub set_aside: Option<&'a SetAside>,
    /// Which checks the landing has compared again for a change inside their inputs.
    pub doubted: &'a Doubted,
    /// Check-history scoring records shared across planning and recheck passes of this landing.
    pub history: &'a std::sync::Arc<GateHistory>,
}

impl Landing {
    /// Runs the gate, leaving out the checks in `excused` as known to fail. When every fault is
    /// a confirmed failure of a check that fails at the tip too, adds those checks to
    /// `excused` and runs the gate again. If staging advances during the gate or baseline check
    /// and touches an input of a confirmed failing check, that check cannot be filed. The gate
    /// then runs again without it, for the landing's next pass to judge it (see
    /// `super::set_aside`). When it cannot be set aside, returns the new tip and the partial
    /// passing families for the caller to rebase and carry over.
    #[allow(clippy::too_many_lines)] // One gate and every way its faults can be settled.
    pub(super) fn gate_pass(
        &self,
        ctx: &Context,
        pass: &Pass<'_>,
        excused: &mut Excused,
        mut seed: Option<crate::checks::SeedGate<'_>>,
    ) -> Result<GateRun, MovedTip> {
        let mut left_incomplete = 0;
        let mut left_builds = LeftBuilds::default();
        loop {
            let gated = self.gate.run_with_history(
                ctx,
                pass.tree,
                pass.options,
                pass.carried,
                excused,
                crate::checks::GatePreparation {
                    history: pass.history,
                    seed: seed.take(),
                    ends_at_fault: on_older_base(pass, &left_builds.others(excused)),
                },
            );
            let mut gated = match pass.earlier {
                Some(earlier) if pass.carried.is_some() => earlier.merge(gated),
                _ => gated,
            };
            if let Some(turns) = pass.turns.filter(|_| !gated.run.passed()) {
                turns.end();
            }
            match self.judge_builds(ctx, pass, &mut gated, excused, &mut left_builds) {
                Builds::LeftOut => continue,
                Builds::Refused => return Ok(gated),
                Builds::Unjudged => {}
            }
            // A check left out as known to fail still runs when the change edits its own
            // file, and then its failure is the change's. One left to the replay never does.
            let Some(failed) = gated
                .confirmed_failures()
                .filter(|failed| !failed.iter().any(|c| excused.contains_key(c)))
            else {
                if left_incomplete < INCOMPLETE_ROUNDS
                    && Self::leave_incomplete(pass, &gated, excused)
                {
                    left_incomplete += 1;
                    continue;
                }
                note_older_base(pass, &mut gated, &left_builds.others(excused));
                return Ok(gated);
            };
            // Only train verifiers attribute repair failures. Never file them on staging.
            if pass.repair.is_some() || steps::stop_requested() {
                return Ok(gated);
            }
            if let Some(why) = self.fails_on_own_lines(ctx, pass, &failed, &gated.run) {
                gated.base = Some(why);
                return Ok(gated);
            }
            if self.fixed_since_base(ctx, pass, &failed)
                && Self::leave_to_replay(pass, &failed, excused)
            {
                continue;
            }
            if pass.replays
                && let Ok(tip) = ctx.git.tip(&ctx.config.repository.staging)
                && tip != pass.rebased.onto
            {
                let at_tip = self.known_failures_at(
                    ctx,
                    &tip,
                    (&pass.rebased.onto, &pass.rebased.head),
                    pass.options.ticket.as_ref(),
                    &failed,
                    &|check| pass.own.contains(check),
                );
                let known: Vec<CheckName> = failed
                    .iter()
                    .filter(|check| {
                        at_tip.held.contains_key(*check)
                            || at_tip.settled.iter().any(|v| v.check == **check)
                    })
                    .cloned()
                    .collect();
                if !known.is_empty() && Self::leave_to_replay(pass, &known, excused) {
                    continue;
                }
            }
            let compared_at = ctx.clock.now();
            let mut compared =
                match self.compared_at_base(ctx, pass, &failed, &gated.run.failed_keys) {
                    Ok(compared) => compared,
                    Err(why) => {
                        self.gate.tip_unknown(&failed, pass.options);
                        gated.base = Some(format!("not compared with the tip: {why}"));
                        return Ok(gated);
                    }
                };
            // An open regression holds these, so they were not run at the base. The replay of a
            // landing on an older base asks again, by what has landed since.
            let known = std::mem::take(&mut compared.known);
            let failed = left_out_as_known(pass, failed, known, excused);
            if failed.is_empty() {
                continue;
            }
            if !compared.passed.is_empty() {
                evidence::refuse(&mut gated, &failed, &compared);
                return Ok(gated);
            }
            let verdicts = compared.verdicts;
            if (pass.onto_tip || !pass.replays)
                && let Some(base) = verdicts.iter().find(|v| {
                    let message = gated
                        .run
                        .failures
                        .iter()
                        .find(|f| f.check == v.check)
                        .and_then(|f| f.message.as_deref());
                    v.different_diagnostics(self.gate.as_ref(), message)
                })
            {
                gated.base = Some(format!(
                    "{} reports different diagnostics on staging",
                    base.check
                ));
                return Ok(gated);
            }
            let own = own_failing_at_base(pass, &failed, &verdicts);
            if !own.is_empty() {
                let Some(ticket) = &pass.options.ticket else {
                    return Ok(gated);
                };
                for check in &own {
                    excused.insert(check.clone(), ticket.clone());
                }
            }
            // The gate runs again with them left out, listed under the landing ticket in
            // `known_failing`.
            let failed: Vec<CheckName> = failed.into_iter().filter(|c| !own.contains(c)).collect();
            if failed.is_empty() {
                continue;
            }
            let mut older = !pass.onto_tip;
            let all_fail = failed.iter().all(|check| {
                verdicts
                    .iter()
                    .any(|v| v.check == *check && v.outcome == Outcome::Fail)
            });
            if older && all_fail && Self::leave_to_replay(pass, &failed, excused) {
                continue;
            }
            let any_confirmed = verdicts.iter().any(|v| v.outcome == Outcome::Fail);
            if pass.onto_tip && any_confirmed {
                if steps::stop_requested() {
                    return Ok(gated);
                }
                let onto = &pass.rebased.onto;
                let confirmed: Vec<&CheckVerdict> = (verdicts.iter())
                    .filter(|verdict| verdict.outcome == Outcome::Fail)
                    .collect();
                let keys = gated.run.failed_keys.iter();
                let answer =
                    file_confirmed_failures(ctx, onto, &confirmed, keys, pass.doubted, excused);
                match answer {
                    Ok(unfiled) => gated.unfiled_regressions = unfiled,
                    // The base this gate judged the change on is now older than the tip.
                    Err(ConfirmError::Moved(_)) if pass.replays => {
                        if all_fail && Self::leave_to_replay(pass, &failed, excused) {
                            continue;
                        }
                        older = true;
                    }
                    Err(ConfirmError::Moved(current)) => {
                        let took = ctx.clock.now().seconds_since(compared_at);
                        let passes =
                            |v: &CheckVerdict| matches!(v.outcome, Outcome::Pass | Outcome::Flaky);
                        if verdicts.iter().any(|v| v.absent || passes(v)) {
                            // The change breaks a check that passes without it, or adds one
                            // that fails.
                            older = true;
                        } else if all_fail
                            && !confirmed.iter().any(|v| self.gate.package_check(&v.check))
                            && Self::set_aside(ctx, pass, &confirmed, &mut gated, took, excused)
                        {
                            continue;
                        } else if gated.unfiled_regressions.is_empty() {
                            return Err(MovedTip {
                                tip: current,
                                partial: Box::new(without_failed_families(gated, &failed)),
                                cause: "while the gate's failures were compared at the tip, \
                                        and touched their inputs",
                            });
                        }
                    }
                    Err(ConfirmError::TipError(error)) => {
                        gated.base = Some(format!("could not confirm the staging tip: {error}"));
                        return Ok(gated);
                    }
                }
            }
            describe_unresolved(
                &mut gated,
                &failed,
                &verdicts,
                pass,
                older,
                &ctx.config.repository.staging,
            );
            if gated.base.is_some() {
                return Ok(gated);
            }
        }
    }

    /// Runs `checks` at `onto`, the tip the landing was rebased onto or a newer one, in a
    /// landing tree checked out there. A landing that holds no landing tree waits for one, as a
    /// replay's recheck does (see [`Landing::wait_for_tree_until`]). It holds no `staging` lease
    /// either, because a gate that does not pass ends its turn before any comparison. A landing
    /// that holds a tree never waits, or two could wait for each other: it uses a free tree, or
    /// else its own, which is then checked out at the rebased commit again. Nor does a cloud
    /// container wait, whose one tree is its checkout. `Err` says why the checks did not run.
    pub(super) fn at_base(
        &self,
        ctx: &Context,
        pass: &Pass<'_>,
        onto: &Commit,
        checks: &[CheckName],
        settled: &mut dyn FnMut() -> bool,
    ) -> Result<super::comparison::RunOutcome, String> {
        let n = checks.len();
        let word = if n == 1 { "check" } else { "checks" };
        steps::step(format!(
            "running {n} failing {word} at the tip {}",
            short(onto)
        ));
        let holder = format!("{}:base", pass.holder);
        if !pass.borrowable && !self.trees.lends_only_tree() {
            let families = families_of(checks, &[]);
            let mut answered = false;
            let tree = self
                .wait_for_tree_until(ctx, &holder, onto, &families, TREE_WAIT_S, |polls| {
                    if polls > 0 && settled() {
                        answered = true;
                        return true;
                    }
                    false
                })
                .map_err(|e| e.to_string())?;
            if answered {
                return Ok(super::comparison::RunOutcome::Settled);
            }
            let tree = tree.ok_or_else(|| self.tree_wait_timeout(TREE_WAIT_S))?;
            return Ok(super::comparison::RunOutcome::Ran(
                self.run_in_landing_tree(ctx, &tree, onto, checks, &[], None, pass.options),
            ));
        }
        if let Ok(compared) = self.checks_in_landing_tree(ctx, &holder, onto, checks, pass.options)
        {
            return Ok(super::comparison::RunOutcome::Ran(compared));
        }
        if !pass.borrowable {
            return Err(NO_FREE_TREE.to_owned());
        }
        // The landing's own tree, asked for again under the landing's name, is checked out at
        // the tip and then back at the rebased commit, which the gate runs on again.
        let moved = self.trees.lease_landing(pass.holder, onto);
        if !matches!(&moved, Ok(Some(tree)) if tree.tree == pass.tree.tree) {
            self.trees
                .lease_landing(pass.holder, &pass.rebased.head)
                .map_err(|e| e.to_string())?;
            return Err(format!(
                "{} could not be checked out at the tip",
                pass.tree.tree
            ));
        }
        let compared = self.gate.run_checks(ctx, pass.tree, checks, pass.options);
        match self.trees.lease_landing(pass.holder, &pass.rebased.head) {
            Ok(Some(tree)) if tree.tree == pass.tree.tree => {
                Ok(super::comparison::RunOutcome::Ran(compared))
            }
            _ => Err(format!(
                "{} could not be checked out at the rebased commit again",
                pass.tree.tree
            )),
        }
    }

    /// Runs the selected checks at `commit` in a landing tree and frees the tree afterward.
    pub(super) fn checks_in_landing_tree(
        &self,
        ctx: &Context,
        holder: &str,
        commit: &Commit,
        checks: &[CheckName],
        options: &RunOptions,
    ) -> Result<Vec<CheckVerdict>, Error> {
        self.checks_and_families_in_landing_tree(ctx, holder, commit, checks, &[], options)
    }

    /// [`Landing::checks_in_landing_tree`] for `checks` and every check of each of `families`,
    /// in the free landing tree that built the most of the products they need.
    pub(super) fn checks_and_families_in_landing_tree(
        &self,
        ctx: &Context,
        holder: &str,
        commit: &Commit,
        checks: &[CheckName],
        families: &[String],
        options: &RunOptions,
    ) -> Result<Vec<CheckVerdict>, Error> {
        let tree = self
            .lease_tree_for(holder, commit, &families_of(checks, families))?
            .ok_or_else(|| Error::Conflict(NO_FREE_TREE.to_owned()))?;
        Ok(self.run_in_landing_tree(ctx, &tree, commit, checks, families, None, options))
    }

    /// Leases the free landing tree, checked out at `commit`, that built the most of the
    /// products `families` need; `None` when every landing tree is busy.
    ///
    /// Any landing tree would do for correctness, but one that last built other products
    /// builds these nearly from scratch. A comparison of failing checks at the tip leased
    /// whichever tree was free: in the four days to 2026-12-18, 159 landing builds at the
    /// unchanged tip cost 17 core-hours, a `client-tests` build there a median of about half
    /// an hour of CPU, though another landing tree held that product a few commits back.
    pub(super) fn lease_tree_for(
        &self,
        holder: &str,
        commit: &Commit,
        families: &[String],
    ) -> Result<Option<GateTree>, Error> {
        let products = self.gate.family_products(families);
        if products.is_empty() {
            self.trees.lease_landing(holder, commit)
        } else {
            self.trees
                .lease_landing_for_products(holder, commit, &products)
        }
    }

    /// Runs `checks` and every check of `families` (with `both`, each one both sides touch) in
    /// the leased landing tree `tree`, then frees it, recording that its builds match `commit`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn run_in_landing_tree(
        &self,
        ctx: &Context,
        tree: &GateTree,
        commit: &Commit,
        checks: &[CheckName],
        families: &[String],
        both: Option<&Sides>,
        options: &RunOptions,
    ) -> Vec<CheckVerdict> {
        let verdicts = self
            .gate
            .run_checks_and_families(ctx, tree, checks, families, both, options);
        if let Err(error) = self.trees.release_landing(&tree.tree, Some(commit)) {
            eprintln!("ignite: landing tree {} not freed: {error}", tree.tree);
        }
        verdicts
    }
}

/// The families of `checks` and of `families`, each once: what a tree that runs them builds.
fn families_of(checks: &[CheckName], families: &[String]) -> Vec<String> {
    let of_checks = checks.iter().map(|check| check.family().to_owned());
    let all: BTreeSet<String> = of_checks.chain(families.iter().cloned()).collect();
    all.into_iter().collect()
}

/// How many times one pass runs its gate again without the checks that were incomplete. A gate
/// without them may choose others, so a fault of the machine could go on finding new ones.
const INCOMPLETE_ROUNDS: u32 = 3;

/// Why a landing that needed a landing tree at once found none.
pub(super) const NO_FREE_TREE: &str = "no landing tree is free";

/// The checks of the landing ticket's own regressions (`pass.own`) that failed in the gate and
/// fail at the base as well: in strict mode the tip the landing was rebased onto, by verdict its
/// base. The change did not break them, so they no longer refuse the landing; the landing then
/// releases its ticket instead of closing it (see `crate::claim::off_checks::Held::settle`). A
/// check of the ticket that passes at the base and fails in the gate still refuses it, because
/// the change broke it.
///
/// A regression ticket once held 52 checks from eight landings, two of which had never passed,
/// and its worker's fix for the first was refused three times because the gate ran every check
/// the ticket held as a check the change fixes.
fn own_failing_at_base(
    pass: &Pass<'_>,
    failed: &[CheckName],
    verdicts: &[CheckVerdict],
) -> BTreeSet<CheckName> {
    verdicts
        .iter()
        .filter(|v| v.outcome == Outcome::Fail && failed.contains(&v.check))
        .filter(|v| pass.own.contains(&v.check))
        .map(|v| v.check.clone())
        .collect()
}

/// Records what the baseline check found for each failure that still refuses the landing.
/// `older` says that the base is older than the tip, so that no failure was filed there.
///
/// A check that the hub's cloud baseline answers `Passed` for failed at the tip in a cloud
/// container, and a fleet machine passed it at the same tip with the same inputs. Until
/// 2026-12-18 it was listed with the checks that pass at the base, as "the failure is this
/// change's", so a cloud session was told to fix five client tests that failed only in its
/// container. It goes in `fleet_only` instead.
pub(super) fn describe_unresolved(
    gated: &mut GateRun,
    failed: &[CheckName],
    verdicts: &[CheckVerdict],
    pass: &Pass<'_>,
    older: bool,
    staging: &str,
) {
    let base = short(&pass.rebased.onto);
    let mut unresolved = Vec::new();
    let mut added = Vec::new();
    for check in failed {
        if verdicts.iter().any(|v| v.check == *check && v.absent) {
            added.push(check.as_str());
            continue;
        }
        let outcome = verdicts
            .iter()
            .find(|v| v.check == *check)
            .map(|v| v.outcome);
        match outcome {
            Some(Outcome::Fail) if older => {
                unresolved.push(format!("{check} fails at the older base too"));
            }
            Some(Outcome::Fail) => match gated.unfiled_regressions.get(check) {
                Some(UnfiledRegression::Passed) => gated.fleet_only.push(check.clone()),
                Some(problem) => {
                    unresolved.push(format!("{check} fails at {staging} {base} too. {problem}"));
                }
                None => {}
            },
            Some(Outcome::Pass | Outcome::Flaky) => {
                gated.passes_at_base.push(check.clone());
            }
            Some(Outcome::Incomplete) | None => {
                unresolved.push(format!("{check} has no conclusive result at the base"));
            }
        }
    }
    if !added.is_empty() {
        unresolved.insert(
            0,
            format!(
                "{} not at {base}: new or renamed in this change, so the failure is this change's",
                added.join(", ")
            ),
        );
    }
    gated
        .unfiled_regressions
        .retain(|_, problem| *problem != UnfiledRegression::Passed);
    if !gated.passes_at_base.is_empty() {
        let passing: Vec<&str> = gated.passes_at_base.iter().map(CheckName::as_str).collect();
        unresolved.insert(
            0,
            format!(
                "{} passes at {base}, so the failure is this change's",
                passing.join(", ")
            ),
        );
    }
    if !gated.fleet_only.is_empty() {
        let names: Vec<&str> = gated.fleet_only.iter().map(CheckName::as_str).collect();
        unresolved.push(format!(
            "{} fails at {staging} {base} in this container too, but a fleet machine passed it \
             there, so the failure is the container's and only the fleet can tell whether this \
             change breaks it",
            names.join(", ")
        ));
    }
    gated.base = (!unresolved.is_empty()).then(|| unresolved.join(". "));
}

fn verified_ancestor(ctx: &Context, tip: &Commit) -> Result<Commit, Error> {
    let verified = ctx.git.tip(&ctx.config.repository.master)?;
    if !ctx.git.is_ancestor(&verified, tip)? {
        return Err(Error::Conflict(format!(
            "the verified commit {verified} is no longer an ancestor of {tip}"
        )));
    }
    Ok(verified)
}

pub(super) enum ConfirmError {
    Moved(Commit),
    TipError(Error),
}

/// Checks whether staging advanced in a way that could have fixed a confirmed failure, and
/// otherwise files each confirmed failure with the hub. Records successful filings in
/// `excused` and returns the errors for the rest.
pub(super) fn file_confirmed_failures<'a>(
    ctx: &Context,
    onto: &Commit,
    confirmed: &[&CheckVerdict],
    candidate_keys: impl Iterator<Item = &'a ResultKey>,
    doubted: &Doubted,
    excused: &mut Excused,
) -> Result<BTreeMap<CheckName, UnfiledRegression>, ConfirmError> {
    match ctx.git.tip(&ctx.config.repository.staging) {
        Ok(current)
            if current != *onto && may_have_fixed(ctx, onto, &current, confirmed, doubted) =>
        {
            return Err(ConfirmError::Moved(current));
        }
        Ok(_) => {}
        Err(error) => return Err(ConfirmError::TipError(error)),
    }
    let verified = verified_ancestor(ctx, onto);
    let candidate_keys: BTreeMap<_, _> = candidate_keys.map(|key| (&key.check, key)).collect();
    let mut unfiled = BTreeMap::new();
    for verdict in confirmed {
        let candidate = candidate_keys.get(&verdict.check).copied();
        let problem = match file(ctx, onto, &verified, verdict, candidate) {
            Ok(BaselineResolution::Repair { ticket }) => {
                excused.insert(verdict.check.clone(), ticket);
                continue;
            }
            Ok(BaselineResolution::Moved { tip }) => return Err(ConfirmError::Moved(tip)),
            Ok(BaselineResolution::Verification { ticket }) => {
                awaited(ticket, evidence(onto, verdict, candidate, false), verdict)
            }
            Ok(BaselineResolution::Passed) => UnfiledRegression::Passed,
            Err(error) => {
                eprintln!(
                    "ignite: the regression of {} was not filed: {error}",
                    verdict.check
                );
                UnfiledRegression::Filing(error)
            }
        };
        unfiled.insert(verdict.check.clone(), problem);
    }
    Ok(unfiled)
}

/// Asks the fleet to verify `confirmed`, which fail at `onto`, a `staging` commit that is no
/// longer the tip. Only a cloud session asks: its landing cannot leave out a check until the
/// fleet has run it, wherever the tip is. `None` on a fleet machine, and when the hub needs the
/// failure at the tip to answer for one of them.
pub(super) fn verify_superseded<'a>(
    ctx: &Context,
    onto: &Commit,
    confirmed: &[&CheckVerdict],
    candidate_keys: impl Iterator<Item = &'a ResultKey>,
) -> Option<BTreeMap<CheckName, UnfiledRegression>> {
    let candidate_keys: BTreeMap<_, _> = candidate_keys.map(|key| (&key.check, key)).collect();
    confirmed
        .iter()
        .map(|verdict| {
            let candidate = candidate_keys.get(&verdict.check).copied();
            let evidence = evidence(onto, verdict, candidate, true)?;
            let problem = match ctx.hub.resolve_cloud_baseline(Some(&evidence)) {
                Ok(Some(BaselineResolution::Verification { ticket })) => {
                    awaited(ticket, Some(evidence), verdict)
                }
                Ok(Some(BaselineResolution::Passed)) => UnfiledRegression::Passed,
                Ok(_) => return None,
                Err(error) => {
                    eprintln!(
                        "ignite: no verification of {} was asked for: {error}",
                        verdict.check
                    );
                    return None;
                }
            };
            Some((verdict.check.clone(), problem))
        })
        .collect()
}

/// The failure `reported` to the hub, which waits for the fleet to run the request `ticket`.
fn awaited(
    ticket: TicketId,
    reported: Option<BaselineFailure>,
    verdict: &CheckVerdict,
) -> UnfiledRegression {
    let question = reported.map(|failure| {
        Box::new(crate::checks::FleetQuestion {
            inputs: verdict.inputs.clone(),
            report: BaselineFailure {
                waiting: Some(ticket.clone()),
                ..failure
            },
        })
    });
    UnfiledRegression::Verification { ticket, question }
}

/// What a cloud session reports of `verdict`, a failure at the `staging` commit `baseline`, when
/// `candidate` is the key of the same check's failure with the change.
fn evidence(
    baseline: &Commit,
    verdict: &CheckVerdict,
    candidate: Option<&ResultKey>,
    superseded: bool,
) -> Option<BaselineFailure> {
    let (key, candidate) = verdict.failed_key.as_ref().zip(candidate)?;
    // A failure seen at an older commit has that commit's input hash, so it is reported there.
    let seen_at = verdict.seen_at.as_ref();
    (key.check == candidate.check && key.platform == candidate.platform).then(|| BaselineFailure {
        baseline: seen_at.unwrap_or(baseline).clone(),
        key: key.clone(),
        candidate_hash: candidate.hash.clone(),
        superseded: superseded || seen_at.is_some(),
        waiting: None,
    })
}

/// Keeps of `gated`, which did not pass, only the families that a later gate can carry over:
/// those it judged to the end or carried over itself, except the families of `failed`. A gate
/// that ends early lists families it never ran, so a family counts only when every check
/// planned for it passed (see [`GateRun::finished`]). Nothing is kept when the gate could not
/// vouch for the source it read.
pub(super) fn without_failed_families(mut gated: GateRun, failed: &[CheckName]) -> GateRun {
    let faults = &gated.run.incomplete_families;
    let builds = &gated.run.listing_build_failures;
    let unsure = faults.iter().any(|(name, _)| !gated.scoped.contains(name));
    let keeps = |family: &str| {
        !unsure
            && !faults.iter().any(|(f, _)| f == family)
            && !builds.iter().any(|f| f.family == family)
            && !failed.iter().any(|check| check.family() == family)
            && (gated.finished.contains(family) || gated.carried.iter().any(|f| f == family))
    };
    let kept: BTreeSet<String> = (gated.scoped.iter())
        .filter(|family| keeps(family))
        .cloned()
        .collect();
    gated.scoped.retain(|family| kept.contains(family));
    gated
        .run
        .outcomes
        .retain(|(check, _)| kept.contains(check.family()));
    gated
        .known_failing
        .retain(|(check, _)| kept.contains(check.family()));
    gated
        .left_by_family
        .retain(|family, _| kept.contains(family));
    gated
        .run
        .cold_families
        .retain(|family| kept.contains(family));
    gated
        .run
        .passed_keys
        .retain(|key| kept.contains(key.check.family()));
    gated.run.failures.clear();
    gated.run.failed_keys.clear();
    gated.run.incomplete_families.clear();
    gated.run.unlisted.clear();
    gated.run.listing_build_failures.clear();
    gated.run.build_failures.clear();
    gated.run.skipped = 0;
    gated
}

/// Builds a [`Passed`] from `partial` when at least one unaffected family passed.
pub(super) fn partial_passed(
    head: &Commit,
    changed: &[String],
    partial: GateRun,
) -> Option<Passed> {
    (!partial.scoped.is_empty()).then(|| Passed::partial(head.clone(), changed.to_vec(), partial))
}

/// Resolves the confirmed failure with the hub. A fleet filing can also queue a historical
/// search when there is a verified ancestor to search from.
fn file(
    ctx: &Context,
    tip: &Commit,
    verified: &Result<Commit, Error>,
    verdict: &CheckVerdict,
    candidate: Option<&ResultKey>,
) -> Result<BaselineResolution, Error> {
    let report = RegressionReport {
        check: verdict.check.clone(),
        first_bad: tip.clone(),
        last_good: verified.as_ref().unwrap_or(tip).clone(),
        caused_by: None,
        output: verdict.output.clone(),
        suspects: Vec::new(),
        platform: verdict.platform,
        search: verified.as_ref().err().map(|error| CulpritSearch::NotRun {
            why: format!("the verified ancestor could not be read: {error}"),
        }),
        found_by: FoundBy::Landing,
        detected_at: Some(tip.clone()),
    };
    let evidence = evidence(tip, verdict, candidate, false);
    if let Some(resolved) = ctx.hub.resolve_cloud_baseline(evidence.as_ref())? {
        return match (&resolved, &verdict.seen_at) {
            // Not a move of the tip: the fleet ran the check again after the landing asked what
            // is known of it. That run may have passed or failed, so no repair is promised here.
            // The next comparison sees the run and compares the check at the tip.
            (BaselineResolution::Moved { tip: now }, Some(seen)) if now == tip => {
                Err(Error::Conflict(format!(
                    "a newer fleet run superseded the failure seen at {}, so the next landing \
                     runs the check at the tip",
                    short(seen)
                )))
            }
            _ => Ok(resolved),
        };
    }
    let filed = if report.search.is_some() {
        ctx.hub.regression(&report)?
    } else {
        ctx.hub.landing_regression(&LandingRegression {
            report,
            inputs: verdict.inputs.clone(),
            // The key of a failure seen at an older commit does not hold at this one.
            input_hash: (verdict.failed_key.as_ref())
                .filter(|_| verdict.seen_at.is_none())
                .map(|key| key.hash.clone()),
        })?
    };
    Ok(BaselineResolution::Repair {
        ticket: filed.ticket,
    })
}
