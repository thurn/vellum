//! The recheck that a landing by verdict runs while it waits for its turn (see
//! `super::turn::ahead`).

use ignite_core::ids::CheckName;

use super::super::turn::ahead::Waits;
use super::cleared::{Ended, all_cleared, passed};
use super::planned::{Planner, Recheck, replay_candidate};
use super::turn::Turns;
use super::{Landing, Stop, held, short};
use crate::checks::RunOptions;
use crate::server::Context;
use crate::steps;

/// What a landing plans the recheck of its next pass from while it waits for its turn.
pub(in crate::land) struct Ahead<'a> {
    pub(super) planner: &'a Planner<'a>,
    /// The checks that the gate left to the replay and no pass has cleared yet.
    pub(super) left: &'a [CheckName],
    pub(super) options: &'a RunOptions,
}

impl Landing {
    /// Runs the recheck of the landing's turn on the tip of `waits`, in the tree it keeps. What
    /// passed is kept for the turn as after any pass. False when the landing has to leave the
    /// queue, because a check did not pass or the change does not replay: the pass that follows
    /// finds that again and answers for it, without the lease.
    pub(in crate::land) fn check_ahead(
        &self,
        ctx: &Context,
        holder: &str,
        ahead: &Ahead<'_>,
        waits: Waits,
        turns: &mut Turns,
    ) -> bool {
        turns.begin_ahead(waits);
        let passed = self.run_ahead(ctx, holder, ahead, turns).unwrap_or(false);
        turns.end_ahead(passed);
        passed
    }

    fn run_ahead(
        &self,
        ctx: &Context,
        holder: &str,
        ahead: &Ahead<'_>,
        turns: &mut Turns,
    ) -> Result<bool, Stop> {
        let Some(tip) = turns.ahead_onto() else {
            return Ok(true);
        };
        let planner = ahead.planner;
        let candidate = replay_candidate(self, ctx, planner.source, &tip)?;
        // A run for an earlier tip may have cleared some of them.
        let mut owed_left = ahead.left.to_vec();
        owed_left.retain(|check| !turns.is_cleared_ahead(check));
        let plan = planner.plan(self, ctx, candidate, &owed_left)?;
        let candidate = &plan.candidate;
        let recheck = planner.recheck(&plan, &owed_left);
        // A check that fails on `staging` as well needs its ticket, or the lease to file one, so it
        // is left to the turn (see `Landing::judge_on_staging`).
        let must_pass = [planner.repairs, planner.held];
        let ticket = ahead.options.ticket.as_ref();
        let open = self.known_on_replay(ctx, candidate, ticket, recheck.checks, &must_pass);
        let mut known: Vec<CheckName> = open.into_keys().collect();
        let failing = turns.fails_on_staging.iter().map(|key| &key.check);
        known.extend(failing.filter(|check| recheck.covers(check)).cloned());
        let mut checks = recheck.checks.to_vec();
        checks.retain(|check| !known.contains(check));
        let full = Recheck {
            checks: &checks,
            known: &known,
            ..recheck
        };
        let reused = turns.valid_verdicts(ctx, self.gate.as_ref(), &candidate.onto);
        let (_, owed) = held::settled(turns, full.held);
        let mut left = checks.clone();
        left.retain(|check| !reused.contains_key(check));
        let recheck = Recheck {
            checks: &left,
            held: &owed,
            ..full
        };
        if recheck.is_empty() {
            return Ok(true);
        }
        steps::step(format!(
            "checking replay {} while waiting for this landing's turn",
            short(&candidate.head)
        ));
        let options = RunOptions {
            verb: "replay".into(),
            ..ahead.options.clone()
        };
        let counting = recheck.counting(&ctx.config.land.recheck_on_overlap);
        let mut rest = recheck.checks.to_vec();
        rest.retain(|check| !counting.contains(check));
        let alone = Recheck {
            checks: &counting,
            repairs: &[],
            families: &[],
            held: &[],
            merged: None,
            ..recheck
        };
        let rest = Recheck {
            checks: &rest,
            ..recheck
        };
        let run = |part: &Recheck<'_>, full: &Recheck<'_>, turns: &mut Turns, more: bool| {
            let seconds = &mut 0.0;
            self.replay_verdicts(
                ctx, holder, candidate, part, &reused, full, &options, turns, seconds, more,
            )
        };
        // As in `Landing::check_replay`, the checks whose pass counts on any tip run by
        // themselves, so that no later pass runs them again.
        if !counting.is_empty() {
            let ran = run(&alone, &alone, turns, !rest.is_empty())?;
            let (mut done, ended) = match &ran {
                Ok((verdicts, _)) => (passed(verdicts), false),
                Err(Ended { passed, .. }) => (passed.clone(), true),
            };
            done.retain(|check| counting.contains(check));
            turns.cleared_ahead(done);
            if let Ok((verdicts, _)) = &ran
                && !all_cleared(&counting, full.left, verdicts)
            {
                return Ok(false);
            }
            // The turn that has begun meanwhile, or the run for the newer tip, does the rest.
            let staging = &ctx.config.repository.staging;
            if ended || rest.is_empty() {
                return Ok(true);
            }
            if turns.granted_now() || ctx.git.tip(staging).is_ok_and(|now| now != tip) {
                turns.owes_untimed();
                return Ok(true);
            }
        }
        let ran = run(&rest, &full, turns, false)?;
        // A run that ended early says nothing against the change.
        Ok(ran.map_or(true, |(verdicts, held)| {
            let mut judged = full.judged(&verdicts);
            judged.retain(|check| !counting.contains(check));
            held::unproven(&owed, &held).is_empty() && all_cleared(&judged, full.left, &verdicts)
        }))
    }
}
