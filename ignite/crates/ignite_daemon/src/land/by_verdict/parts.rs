//! The order in which a pass runs the checks of its recheck.

use ignite_core::ids::CheckName;

use super::super::stale::Heeds;
use super::recheck::{Checked, Recheck};
use super::turn::Turns;
use super::{Landing, Rebased, Stop, short};
use crate::checks::RunOptions;
use crate::server::Context;
use crate::steps;

impl Landing {
    /// Runs `recheck` on the replayed commit, in up to three parts, each only when the one before
    /// it lets the replay go on:
    ///
    /// 1. The cheap checks of `recheck_on_overlap`. A failure there is compared with `staging`
    ///    before the rest builds anything.
    /// 2. The checks whose pass counts on any tip ([`Recheck::counting`]). A `staging` that moves
    ///    does not end them, because no later pass has to run them again.
    /// 3. The checks that have to pass on the commit that is pushed.
    ///
    /// The second and third part used to be one, so a landing that owed any check of the third,
    /// as nearly every one does, was ended whenever `staging` changed what its checks read. From 7
    /// AM to 4:33 PM Pacific on December 30, 2026, 32 of the 119 builds of one program in replays,
    /// 116 of 423 minutes, were for checks left to the replay that the pass then never finished.
    /// The next pass built the program again.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn check_replay(
        &self,
        ctx: &Context,
        holder: &str,
        candidate: &Rebased,
        recheck: &Recheck<'_>,
        options: &RunOptions,
        switch_on: &[CheckName],
        turns: &mut Turns,
    ) -> Result<Checked, Stop> {
        steps::step(format!("checking replay {}", short(&candidate.head)));
        let priority = &ctx.config.land.recheck_on_overlap;
        let (early, later): (Vec<_>, Vec<_>) = recheck.checks.iter().cloned().partition(|check| {
            priority.contains(check)
                && !recheck.held.contains(check)
                && !recheck.families.iter().any(|f| *f == check.family())
        });
        let counting = recheck.counting(priority);
        let (alone, rest): (Vec<_>, Vec<_>) = later
            .into_iter()
            .partition(|check| counting.contains(check));
        let repairs_in = |checks: &[CheckName]| -> Vec<CheckName> {
            let repairs = recheck.repairs.iter();
            repairs.filter(|c| checks.contains(c)).cloned().collect()
        };
        let early_repairs = repairs_in(&early);
        let mut rest_repairs = recheck.repairs.to_vec();
        rest_repairs.retain(|check| !early_repairs.contains(check));
        let named = |checks, repairs| Recheck {
            checks,
            repairs,
            families: &[],
            held: &[],
            merged: None,
            ..*recheck
        };
        let mut parts = Vec::new();
        if !early.is_empty() {
            parts.push((named(&early, &early_repairs), false));
        }
        if !alone.is_empty() {
            parts.push((named(&alone, &[]), true));
        }
        let last = Recheck {
            checks: &rest,
            repairs: &rest_repairs,
            ..*recheck
        };
        if !last.is_empty() {
            parts.push((last, false));
        }

        let count = parts.len();
        let mut replay_s = 0.0;
        let (mut lines, mut passes, mut cleared) = (Vec::new(), Vec::new(), Vec::new());
        for (n, (part, counts)) in parts.iter().enumerate() {
            let part = if count == 1 { recheck } else { part };
            let more = n + 1 < count;
            // No later recheck owes the checks that count on any tip, so their time is left out
            // of what the next one is expected to take.
            let mut alone_s = 0.0;
            let seconds = if *counts && more {
                &mut alone_s
            } else {
                &mut replay_s
            };
            let mut checked = self.check_replay_part(
                ctx, holder, candidate, part, options, switch_on, turns, seconds, more,
            )?;
            let Checked::Ready(part_lines, part_passes, part_cleared) = &mut checked else {
                checked.cleared_mut().extend(cleared);
                return Ok(checked);
            };
            lines.append(part_lines);
            passes.append(part_passes);
            cleared.append(part_cleared);
            // The rest has to pass on the commit that is pushed, which this replay no longer is.
            if *counts
                && more
                && turns.heeds() != Heeds::Nothing
                && let Ok(tip) = ctx.git.tip(&ctx.config.repository.staging)
                && tip != candidate.onto
            {
                turns.owes_untimed();
                return Ok(Checked::Moved(tip, cleared));
            }
        }
        Ok(Checked::Ready(lines, passes, cleared))
    }
}
