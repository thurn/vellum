//! What a landing learns from the hub about its failing checks before it builds `staging` to
//! compare them (see "Landing" in `docs/ignite.md`).
//!
//! In the 24 hours to 7:40 PM Pacific on 2026-12-23, landings spent about 580 minutes building
//! `staging` itself, three quarters of it in cloud containers. One landing built it at 18 commits
//! for one test. The result cache could not answer, because a check with broad inputs has a new
//! input hash at nearly every commit. The hub already held an open regression for two of the
//! costliest tests, but a cloud session could read only the regressions of its own ticket, and
//! a check left to the replay ran on every new tip whatever the hub knew.
//!
//! So a landing first asks the hub (`Hub::comparisons`):
//!
//! - An open regression says that the check fails on `staging`, when the check failed at a commit
//!   in this one's history and the regression's ticket has landed nothing since. When the
//!   ticket landed a repair that did not work, a later failure that a fleet machine saw counts.
//!   The landing takes the check as already failing under that ticket ([`Landing::held_by`]).
//! - A failure that another landing saw at an older commit answers for this one too, until
//!   something may have fixed it ([`Landing::still_fails`]).
//! - A check that passed at this base, and that nobody has seen failing there since,
//!   refuses the landing without a comparison, once (`super::evidence`).
//! - Otherwise one landing compares the check at a commit, and any other that needs the same
//!   comparison waits for its verdict ([`Landing::compare_once`]).
//!
//! A hub that cannot answer leaves the landing to compare the checks itself.

mod retry;
mod verdict;

use verdict::{from_shared, shared, verdict_at};

use std::collections::BTreeSet;

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::inputs::ChangedPaths;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{
    ComparedCheck, ComparisonReply, ComparisonRequest, ComparisonRun, ComparisonStep, KnownCheck,
    KnownRegression, ResultKey, StagingPass, VerifiedRun,
};

use super::base::Pass;
use super::env::CheckVerdict;
use super::evidence::{PassedBefore, Passes};
use super::publish::is_cloud;
use super::{Landing, Rebased, short};
use crate::checks::{Excused, RunOptions};
use crate::server::Context;
use crate::steps;

/// How long a landing waits for another's comparison before it makes its own, and how often it
/// asks meanwhile. The slowest builds of `staging` took about 11 minutes.
const WAIT_S: f64 = 20.0 * 60.0;
const POLL_S: f64 = 15.0;

/// What a comparison runner did after claiming checks on the hub.
pub(super) enum RunOutcome {
    /// The runner executed the checks and produced their verdicts.
    Ran(Vec<CheckVerdict>),
    /// Existing comparison evidence arrived while waiting for a landing tree, so the runner
    /// withdrew its tree wait without executing the checks.
    Settled,
}

/// What is known of a landing's failing checks on a `staging` commit.
#[derive(Default)]
pub(super) struct Compared {
    /// The checks that fail there by an open regression, with its ticket. They were not run.
    pub known: Excused,
    /// What the others did there.
    pub verdicts: Vec<CheckVerdict>,
    /// The checks that passed on `staging` before. When there is one, the landing is refused for
    /// it, and every check with no verdict was not run.
    pub passed: Vec<PassedBefore>,
}

/// Checks the hub already knows fail at a `staging` commit: either held by an open regression,
/// or settled by another landing's comparison verdict that still applies there.
#[derive(Default)]
pub(super) struct KnownFailures {
    pub held: Excused,
    pub settled: Vec<CheckVerdict>,
}

/// What a landing asks about its failing checks.
pub(super) struct Question<'a> {
    /// Express refusals require exact evidence, even for an open regression.
    pub express: Option<&'a super::express_tip::Evidence>,
    /// The `staging` commit to compare them at.
    pub onto: &'a Commit,
    pub ticket: Option<&'a TicketId>,
    pub checks: &'a [CheckName],
    /// Whether a check may not be excused by an open regression.
    pub refuses_regression: &'a dyn Fn(&CheckName) -> bool,
    /// Whether to wait for another landing's comparison. Never while holding the `staging` lease.
    pub waits: bool,
    /// Which earlier passes on `staging` refuse the landing without a comparison.
    pub passes: Passes<'a>,
    /// The check inputs that failed with the change, when a retry can identify them exactly.
    pub retry: Option<Retry<'a>>,
}

impl Question<'_> {
    /// A completed row owns its slot until it expires. If its evidence does
    /// not match an express failure, Begin cannot grant it. Compare it directly.
    fn occupied(&self, unanswered: &[KnownCheck]) -> Vec<CheckName> {
        if self.express.is_none() {
            return Vec::new();
        }
        unanswered
            .iter()
            .filter(|row| {
                row.runs
                    .iter()
                    .any(|r| r.commit == *self.onto && r.verdict.is_some())
            })
            .map(|row| row.check.clone())
            .collect()
    }
}

pub(super) struct Retry<'a> {
    pub options: &'a RunOptions,
    pub inputs: &'a [ResultKey],
}

/// The comparison of one or more checks that this landing has begun. Dropped before it ended,
/// because the landing was stopped or failed, it lets another landing begin it.
struct Begun<'a> {
    ctx: &'a Context,
    ticket: &'a TicketId,
    commit: &'a Commit,
    checks: Vec<CheckName>,
    verdicts: Vec<ComparedCheck>,
}

impl<'a> Begun<'a> {
    /// Claims the checks the hub offers and returns those this landing will run.
    /// A landing that cannot wait runs the whole request even if some are held elsewhere.
    fn claim(
        ctx: &'a Context,
        ticket: &'a TicketId,
        commit: &'a Commit,
        requested: Vec<CheckName>,
        waits: bool,
    ) -> (Self, Vec<CheckName>) {
        let step = ComparisonStep::Begin {
            commit: commit.clone(),
            checks: requested.clone(),
        };
        let granted = ask(ctx, ticket, step).map(names);
        let begun = Self {
            ctx,
            ticket,
            commit,
            checks: granted.clone().unwrap_or_default(),
            verdicts: Vec::new(),
        };
        let mine = if waits {
            granted.unwrap_or(requested)
        } else {
            requested
        };
        (begun, mine)
    }
}

impl Drop for Begun<'_> {
    fn drop(&mut self) {
        let step = ComparisonStep::End {
            commit: self.commit.clone(),
            checks: std::mem::take(&mut self.checks),
            verdicts: std::mem::take(&mut self.verdicts),
        };
        ask(self.ctx, self.ticket, step);
    }
}

impl Landing {
    /// Those of `checks` that fail at the `staging` commit `onto` by an open regression of
    /// another ticket than `ticket`, the landing's, with the regression's ticket.
    fn known_failing(
        &self,
        ctx: &Context,
        onto: &Commit,
        ticket: Option<&TicketId>,
        checks: &[CheckName],
    ) -> Excused {
        let (Some(ticket), false) = (ticket, checks.is_empty()) else {
            return Excused::new();
        };
        look(ctx, ticket, checks)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|known| {
                let regression = self.held_by(ctx, &known, onto, ticket)?;
                Some((known.check, regression))
            })
            .collect()
    }

    /// The ticket of the open regression by which the check of `row` fails at the `staging`
    /// commit `onto`: the check failed at that commit or an ancestor, and the ticket has landed
    /// nothing between the two that may have fixed it. Never the landing's own ticket, whose
    /// change has to pass the check.
    ///
    /// The regression's first failure is older than any repair the ticket landed. A repair that
    /// did not work therefore ended the excuse for good: on 2026-12-28 at least ten finished
    /// landings were released for two checks whose reopened ticket had landed once. So a failure
    /// that a fleet machine saw since the repair counts as well, until a commit changed the
    /// check's own file or the check passed after it.
    fn held_by(
        &self,
        ctx: &Context,
        row: &KnownCheck,
        onto: &Commit,
        landing: &TicketId,
    ) -> Option<TicketId> {
        let KnownRegression {
            ticket,
            fails_at,
            failures,
            repairs,
        } = row.regression.as_ref()?;
        if ticket == landing || self.gate.package_check(&row.check) {
            return None;
        }
        let unrepaired = |seen: &Commit| {
            within(ctx, seen, onto) && !repairs.iter().any(|fix| after(ctx, fix, seen, onto))
        };
        let still_fails = |seen: &Commit| {
            let verified = row
                .verified
                .iter()
                .filter(|run| run.outcome == Outcome::Pass)
                .map(|run| &run.commit);
            let mut passes = row.passes.iter().map(StagingPass::ran_on).chain(verified);
            unrepaired(seen)
                && !passes.any(|pass| after(ctx, pass, seen, onto))
                && self.unedited(ctx, &row.check, seen, onto)
        };
        (unrepaired(fails_at) || failures.iter().any(still_fails)).then(|| ticket.clone())
    }

    /// Whether no commit between `seen` and `onto` changed the file of `check` itself.
    fn unedited(&self, ctx: &Context, check: &CheckName, seen: &Commit, onto: &Commit) -> bool {
        ctx.git
            .changed(seen, onto)
            .is_ok_and(|changed| !self.gate.edits(check, &ChangedPaths::new(&changed)))
    }

    /// Those of `checks` that need no run on the replay `candidate`, with the ticket each
    /// already fails under on `staging`. One whose own file the change edits runs there all the
    /// same, and one in `must_pass` is the landing's to pass.
    pub(super) fn known_on_replay(
        &self,
        ctx: &Context,
        candidate: &Rebased,
        ticket: Option<&TicketId>,
        checks: &[CheckName],
        must_pass: &[&[CheckName]],
    ) -> Excused {
        let asked: Vec<CheckName> = checks
            .iter()
            .filter(|check| !must_pass.iter().any(|held| held.contains(check)))
            .cloned()
            .collect();
        let mut known = self.known_failing(ctx, &candidate.onto, ticket, &asked);
        if known.is_empty() {
            return known;
        }
        let Ok(changed) = ctx.git.changed(&candidate.onto, &candidate.head) else {
            return Excused::new();
        };
        let changed = ChangedPaths::new(&changed);
        known.retain(|check, _| !self.gate.edits(check, &changed));
        known
    }

    /// What the hub already knows to fail at `onto`, for those of `checks` not excluded by
    /// `refuses` and whose own file the change between `change.0` and `change.1` does not edit.
    ///
    /// A check held by an open regression goes in [`KnownFailures::held`]. One with no open
    /// regression that another landing's comparison already saw fail at `onto` or an ancestor
    /// goes in [`KnownFailures::settled`].
    pub(super) fn known_failures_at(
        &self,
        ctx: &Context,
        onto: &Commit,
        change: (&Commit, &Commit),
        ticket: Option<&TicketId>,
        checks: &[CheckName],
        refuses: &dyn Fn(&CheckName) -> bool,
    ) -> KnownFailures {
        let Some(ticket) = ticket else {
            return KnownFailures::default();
        };
        let Ok(changed) = ctx.git.changed(change.0, change.1) else {
            return KnownFailures::default();
        };
        let changed = ChangedPaths::new(&changed);
        let asked: Vec<CheckName> = checks
            .iter()
            .filter(|check| {
                !refuses(check)
                    && !self.gate.package_check(check)
                    && !self.gate.edits(check, &changed)
            })
            .cloned()
            .collect();
        if asked.is_empty() {
            return KnownFailures::default();
        }
        let Some(rows) = look(ctx, ticket, &asked) else {
            return KnownFailures::default();
        };
        let question = Question {
            express: None,
            onto,
            ticket: Some(ticket),
            checks: &asked,
            refuses_regression: refuses,
            waits: false,
            passes: Passes::Ignored,
            retry: None,
        };
        let mut out = KnownFailures::default();
        for row in rows {
            if let Some(open) = self.held_by(ctx, &row, onto, ticket) {
                out.held.insert(row.check, open);
            } else if let Some((_, verdict)) = self.find_known_verdict(ctx, &question, &row, ticket, false)
                && verdict.outcome == Outcome::Fail
            {
                out.settled.push(verdict);
            }
        }
        out
    }

    /// What `failed`, the confirmed failures of a gate, do at the commit it was rebased onto.
    /// `Err` says why the landing could not run them there.
    pub(super) fn compared_at_base(
        &self,
        ctx: &Context,
        pass: &Pass<'_>,
        failed: &[CheckName],
        inputs: &[ResultKey],
    ) -> Result<Compared, String> {
        let onto = &pass.rebased.onto;
        let ticket = pass.options.ticket.as_ref();
        let own = |check: &CheckName| pass.own.contains(check);
        let question = Question {
            express: None,
            onto,
            ticket,
            checks: failed,
            refuses_regression: &own,
            waits: true,
            passes: Passes::AtBase,
            retry: pass.replays.then_some(Retry {
                options: pass.options,
                inputs,
            }),
        };
        self.compare_once(ctx, &question, |left, settled| {
            self.at_base(ctx, pass, onto, left, settled)
        })
    }

    /// What the checks of `question` do on its `staging` commit: from an open regression, from a
    /// comparison another landing made or is making, and otherwise from `run`, whose verdicts the
    /// hub keeps for other landings. When one of them passed on `staging` before, as
    /// `question.passes` asks, nothing runs and [`Compared::passed`] names it.
    pub(super) fn compare_once<E>(
        &self,
        ctx: &Context,
        question: &Question<'_>,
        mut run: impl FnMut(&[CheckName], &mut dyn FnMut() -> bool) -> Result<RunOutcome, E>,
    ) -> Result<Compared, E> {
        let Question {
            onto,
            ticket,
            checks,
            waits,
            passes,
            ..
        } = *question;
        let retry = retry::Cache::open(ctx, &self.records, question);
        let reuse = |checks: &[CheckName], known: &[KnownCheck]| {
            retry
                .as_ref()?
                .reuse(ctx, self.gate.as_ref(), checks, known)
        };
        let mut compared = Compared::default();
        let mut left: Vec<CheckName> = checks.to_vec();
        let started = ctx.clock.now();
        let mut waiting = None;
        while !left.is_empty() {
            let Some((ticket, known)) =
                ticket.and_then(|ticket| Some((ticket, look(ctx, ticket, &left)?)))
            else {
                let verdicts = match reuse(&left, &[]) {
                    Some(verdicts) => verdicts,
                    None => {
                        match retry::run(retry.as_ref(), ctx, &left, |checks| {
                            run(checks, &mut || false)
                        })? {
                            RunOutcome::Ran(verdicts) => verdicts,
                            RunOutcome::Settled => Vec::new(),
                        }
                    }
                };
                compared.verdicts.extend(verdicts);
                break;
            };
            let (others, unanswered) =
                self.apply_known(ctx, question, ticket, known, &mut compared, &mut left);
            let occupied = question.occupied(&unanswered);
            if !occupied.is_empty() {
                if let RunOutcome::Ran(verdicts) = run(&occupied, &mut || false)? {
                    compared.verdicts.extend(verdicts);
                }
                left.retain(|c| !occupied.contains(c));
                continue;
            }
            compared.passed = refused_for(ctx, ticket, passes.among(ctx, onto, &unanswered));
            if !compared.passed.is_empty() {
                break;
            }
            if let Some(verdicts) = reuse(&left, &unanswered) {
                compared.verdicts.extend(verdicts);
                break;
            }
            let waits = waits && ctx.clock.now().seconds_since(started) < WAIT_S;
            let mut mine = left.clone();
            if waits {
                mine.retain(|c| !others.iter().any(|(other, _)| other == c));
            }
            if !mine.is_empty() {
                let (mut begun, mine) = Begun::claim(ctx, ticket, onto, mine, waits);
                if !mine.is_empty() {
                    waiting = None;
                    self.run_claimed(
                        ctx,
                        question,
                        ticket,
                        retry.as_ref(),
                        &mine,
                        &mut begun,
                        &mut compared,
                        &mut left,
                        &mut run,
                    )?;
                    continue;
                }
            }
            if steps::stop_requested() {
                break;
            }
            if let Some((_, other)) = others.first() {
                waiting.get_or_insert_with(|| {
                    steps::waiting(format!(
                        "the landing of {other} to run the same check at {}",
                        short(onto)
                    ))
                });
            }
            if !left.is_empty() {
                (self.pause)(POLL_S);
            }
        }
        Ok(compared)
    }

    fn apply_known(
        &self,
        ctx: &Context,
        question: &Question<'_>,
        ticket: &TicketId,
        known: Vec<KnownCheck>,
        compared: &mut Compared,
        left: &mut Vec<CheckName>,
    ) -> (BTreeSet<(CheckName, TicketId)>, Vec<KnownCheck>) {
        let mut others = BTreeSet::new();
        let mut unanswered = Vec::new();
        for row in known {
            let check = row.check.clone();
            let exact = question
                .express
                .and_then(|e| e.confirmed(question, &row, ticket));
            let open = if (question.refuses_regression)(&check)
                || (question.express.is_some() && exact.is_none())
            {
                None
            } else {
                self.held_by(ctx, &row, question.onto, ticket)
            };
            if let Some(open) = open {
                compared.known.insert(check.clone(), open);
            } else if let Some(verdict) = match question.express {
                Some(_) => exact
                    .filter(|_| row.regression.is_none())
                    .cloned()
                    .map(from_shared),
                None => self.known_verdict(ctx, question, &row, ticket),
            } {
                compared.verdicts.push(verdict);
            } else {
                let running = row
                    .runs
                    .iter()
                    .find(|r| r.commit == *question.onto && r.ticket != *ticket);
                if let Some(running) = running {
                    others.insert((check, running.ticket.clone()));
                }
                unanswered.push(row);
                continue;
            }
            left.retain(|c| *c != check);
        }
        (others, unanswered)
    }

    #[allow(clippy::too_many_arguments)]
    fn run_claimed<E>(
        &self,
        ctx: &Context,
        question: &Question<'_>,
        ticket: &TicketId,
        retry: Option<&retry::Cache>,
        mine: &[CheckName],
        begun: &mut Begun<'_>,
        compared: &mut Compared,
        left: &mut Vec<CheckName>,
        run: &mut impl FnMut(&[CheckName], &mut dyn FnMut() -> bool) -> Result<RunOutcome, E>,
    ) -> Result<(), E> {
        let mut settled = || self.comparison_settled(ctx, question, ticket, mine);
        match retry::run(retry, ctx, mine, |checks| run(checks, &mut settled))? {
            RunOutcome::Ran(verdicts) => {
                if !steps::stop_requested() {
                    begun.verdicts = verdicts.iter().filter_map(shared).collect();
                    if let Some(express) = question.express {
                        for verdict in &mut begun.verdicts {
                            if verdict.outcome == Outcome::Fail {
                                verdict.express.clone_from(&express.command);
                            }
                        }
                    }
                }
                for failed in verdicts.iter().filter(|v| v.outcome == Outcome::Fail) {
                    self.records
                        .note_compared(ctx, &failed.check, question.onto);
                }
                compared.verdicts.extend(verdicts);
                left.retain(|c| !mine.contains(c));
            }
            RunOutcome::Settled => {
                let n = mine.len();
                let word = if n == 1 { "check" } else { "checks" };
                steps::step(format!(
                    "withdrawing the landing tree wait for {n} {word} at {}: \
                     comparison evidence arrived",
                    short(question.onto)
                ));
            }
        }
        Ok(())
    }

    /// Whether existing hub comparison evidence now answers at least one check in `checks` at
    /// `question.onto`, so a caller awaiting a landing tree can withdraw its request and recheck
    /// before starting a replay.
    fn comparison_settled(
        &self,
        ctx: &Context,
        question: &Question<'_>,
        ticket: &TicketId,
        checks: &[CheckName],
    ) -> bool {
        let Some(known) = look(ctx, ticket, checks) else {
            return false;
        };
        let mut unanswered = Vec::new();
        for row in known {
            let open = if (question.refuses_regression)(&row.check) {
                None
            } else {
                self.held_by(ctx, &row, question.onto, ticket)
            };
            if open.is_some()
                || self
                    .find_known_verdict(ctx, question, &row, ticket, false)
                    .is_some()
            {
                return true;
            }
            unanswered.push(row);
        }
        !question
            .passes
            .among(ctx, question.onto, &unanswered)
            .is_empty()
    }

    fn known_verdict(
        &self,
        ctx: &Context,
        question: &Question<'_>,
        row: &KnownCheck,
        ticket: &TicketId,
    ) -> Option<CheckVerdict> {
        let (run, verdict) = self.find_known_verdict(ctx, question, row, ticket, true)?;
        steps::step(format!(
            "{} ran at {} for {}",
            verdict.check,
            short(&run.commit),
            run.ticket
        ));
        Some(verdict)
    }

    fn find_known_verdict<'a>(
        &self,
        ctx: &Context,
        question: &Question<'_>,
        row: &'a KnownCheck,
        ticket: &TicketId,
        // Whether this command's own failures answer: only where the other answer is a
        // build of `staging`, so that they never outweigh a pass on the replay.
        here: bool,
    ) -> Option<(&'a ComparisonRun, CheckVerdict)> {
        let onto = question.onto;
        row.runs
            .iter()
            // A retry needs the complete input evidence in its local cache to
            // carry its own comparison forward to a newer commit.
            .filter(|run| question.retry.is_none() || run.ticket != *ticket || run.commit == *onto)
            .find_map(|run| verdict_at(ctx, run, onto).map(|verdict| (run, verdict)))
            .or_else(|| self.still_fails(ctx, row, onto, ticket, here))
    }

    /// The newest failure of the check of `row` that a landing saw on `staging` at an ancestor of
    /// `onto`, when nothing between the two may have fixed it: no commit changed the check's own
    /// file or belongs to the ticket of its regression, the check passed at none, and no fleet
    /// verification superseded the failure. A fleet run on other inputs at `seen` or later does
    /// that. So does a fleet failure on the same inputs when its regression did not hold the
    /// check, because it is closed or not filed yet, whether the fleet ran it for a request, in
    /// a tip round or in a landing's comparison ([`ComparisonRun::superseded`]).
    ///
    /// Until 2026-12-26 a failure that a newer fleet pass had superseded was reported again by
    /// every landing. The hub could not use it, and three finished landings were released to
    /// wait for a repair that nobody was going to file.
    ///
    /// A verdict used to answer only where none of the check's inputs differs. Between 11:08 and
    /// 11:35 AM Pacific on 2026-12-24, eight cloud landings built the same product at eight
    /// commits and each saw a check of one family fail there. Every card that lands changes an
    /// input of that family.
    fn still_fails<'a>(
        &self,
        ctx: &Context,
        row: &'a KnownCheck,
        onto: &Commit,
        ticket: &TicketId,
        here: bool,
    ) -> Option<(&'a ComparisonRun, CheckVerdict)> {
        // A different package input can remove one diagnostic or introduce another.
        // Only verdict_at, which checks the inputs, can carry this result forward.
        if self.gate.package_check(&row.check) {
            return None;
        }
        row.runs.iter().find_map(|run| {
            // A retry already tried verdict_at. If its inputs moved, compare again
            // instead of reporting this ticket's old failure as new evidence. A failure
            // that this command compared is not old: each pass onto a newer commit used
            // to build `staging` again to see it.
            let here = here
                && !is_cloud(ctx)
                && self.records.compared_here(ctx, &row.check, &run.commit);
            if run.ticket == *ticket && !here {
                return None;
            }
            let verdict = run.verdict.as_ref()?;
            let seen = &run.commit;
            if verdict.outcome != Outcome::Fail || !within(ctx, seen, onto) {
                return None;
            }
            // Nor does an older failure answer in place of one that the fleet has seen as well.
            let fleet_saw = |r: &ComparisonRun| r.superseded && within(ctx, seen, &r.commit);
            if row.runs.iter().any(fleet_saw) {
                return None;
            }
            let passes = row.passes.iter().map(StagingPass::ran_on);
            if row
                .repairs
                .iter()
                .chain(passes)
                .any(|c| after(ctx, c, seen, onto))
            {
                return None;
            }
            // The hub answers such a failure only by asking for a comparison at the tip.
            let hash = verdict.failed_key.as_ref().map(|key| &key.hash);
            let superseded = |fleet: &VerifiedRun| {
                if Some(&fleet.hash) == hash {
                    // A pass on the same inputs already says that only containers fail the check.
                    fleet.outcome == Outcome::Fail
                } else {
                    within(ctx, seen, &fleet.commit) && within(ctx, &fleet.commit, onto)
                }
            };
            if row.verified.iter().any(superseded) {
                return None;
            }
            if !self.unedited(ctx, &row.check, seen, onto) {
                return None;
            }
            Some((
                run,
                CheckVerdict {
                    seen_at: Some(seen.clone()),
                    took_ms: 0,
                    ..from_shared(verdict.clone())
                },
            ))
        })
    }
}

/// Whether the history of `commit` holds `older`.
fn within(ctx: &Context, older: &Commit, commit: &Commit) -> bool {
    ctx.git.is_ancestor(older, commit).unwrap_or(false)
}

/// Whether `onto` holds `fix` and `seen` does not. A commit that git cannot place may be a fix.
fn after(ctx: &Context, fix: &Commit, seen: &Commit, onto: &Commit) -> bool {
    ctx.git.is_ancestor(fix, onto).unwrap_or(true) && !within(ctx, fix, seen)
}

/// `passed` once the hub has recorded that they refuse the landing of `ticket`. None of them when
/// it has not, because the refusal could then repeat forever.
fn refused_for(ctx: &Context, ticket: &TicketId, passed: Vec<PassedBefore>) -> Vec<PassedBefore> {
    if passed.is_empty() {
        return passed;
    }
    let step = ComparisonStep::Refuse {
        checks: passed.iter().map(|p| p.check.clone()).collect(),
    };
    ask(ctx, ticket, step).map_or_else(Vec::new, |_| passed)
}

/// Leaves the checks of `known` out of the gate, each under the ticket of its open regression,
/// or to the replay when the base is older than the tip. Returns the rest of `failed`.
pub(super) fn left_out_as_known(
    pass: &Pass<'_>,
    mut failed: Vec<CheckName>,
    known: Excused,
    excused: &mut Excused,
) -> Vec<CheckName> {
    if known.is_empty() {
        return failed;
    }
    let checks: Vec<CheckName> = known.keys().cloned().collect();
    failed.retain(|check| !known.contains_key(check));
    if pass.onto_tip || !Landing::leave_to_replay(pass, &checks, excused) {
        excused.extend(known);
    }
    failed
}

/// The verdict of a check that fails on `staging` by its open regression, for the code that
/// judges a replay by what its checks did there.
pub(super) fn fails_by_regression(check: &CheckName) -> CheckVerdict {
    CheckVerdict {
        check: check.clone(),
        outcome: Outcome::Fail,
        absent: false,
        failed_key: None,
        platform: None,
        inputs: Vec::new(),
        comparison_patterns: None,
        output: String::new(),
        build_failed: false,
        compile_errors: BTreeSet::new(),
        seen_at: None,
        took_ms: 0,
    }
}

/// What the hub knows of each of `checks`; `None` when it cannot say.
fn look(ctx: &Context, ticket: &TicketId, checks: &[CheckName]) -> Option<Vec<KnownCheck>> {
    let step = ComparisonStep::Look {
        checks: checks.to_vec(),
    };
    Some(ask(ctx, ticket, step)?.checks)
}

fn names(reply: ComparisonReply) -> Vec<CheckName> {
    reply.checks.into_iter().map(|known| known.check).collect()
}

fn ask(ctx: &Context, ticket: &TicketId, step: ComparisonStep) -> Option<ComparisonReply> {
    if matches!(&step, ComparisonStep::End { checks, .. } if checks.is_empty()) {
        return None;
    }
    let request = ComparisonRequest {
        ticket: ticket.clone(),
        os: Os::current()?,
        step,
    };
    match ctx.hub.comparisons(&request) {
        Ok(reply) => Some(reply),
        Err(error) => {
            eprintln!("ignite: the hub knows nothing of {ticket}'s failing checks: {error}");
            None
        }
    }
}
