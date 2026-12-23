//! The rollout policy's answer to modes chosen within a budget of pawprints
//! ([`vellum_engine::card::ModeCount::pawprints`]).
//!
//! The spell costs the same whichever modes it has, so the policy spends the whole budget where
//! it can. It fills what is left with the heaviest modes offered first, repeats allowed, and
//! picks that fill's modes in printed order, the order the engine takes them in.

use vellum_engine::card::{Modal, ModePicks, Purpose};
use vellum_engine::state::{CastStep, Pending};
use vellum_engine::{Choice, Decision, Layout, Opt, UnsignedNumber as _};

use super::Pick;
use super::policy::Policy;

impl<L: Layout> Policy<'_, L> {
    /// The answer to `d` if it picks a mode within a budget of pawprints: the first mode, in
    /// printed order, of the heaviest fill of what is left, or no more modes where none fits.
    pub(super) fn pawprint_mode(&self, d: &Decision<L>, pick: &mut Pick<'_, '_>) -> Option<Choice> {
        if d.prompt.purpose != Purpose::Modes {
            return None;
        }
        let (modal, picks) = self.within_budget()?;
        let mut offered: Vec<(u8, u8)> = (0..d.len())
            .filter_map(|i| match d.candidates.option(Choice::at(i)) {
                Some(Opt::Number(mode)) => {
                    let mode = mode.to_u8_saturating();
                    Some((modal.modes.get(usize::from(mode))?.pawprints, mode))
                }
                _ => None,
            })
            .collect();
        offered.sort_unstable_by(|a, b| b.cmp(a));
        let mut left = modal.choose.budget.saturating_sub(modal.spent(picks));
        let mut first = None;
        for (pawprints, mode) in offered {
            if pawprints <= left {
                // A mode in the fill once is enough to know: which printed place comes first.
                left %= pawprints;
                first = Some(first.map_or(mode, |first: u8| first.min(mode)));
            }
        }
        Some(pick.choose_fixed(d, |c| match c.option() {
            Some(Opt::Number(mode)) => Some(i32::from(first == Some(mode.to_u8_saturating()))),
            Some(Opt::Pass) => Some(i32::from(first.is_none())),
            _ => None,
        }))
    }

    /// The modes of the spell being cast and those picked so far, if it has a budget.
    fn within_budget(&self) -> Option<(&'static Modal, ModePicks)> {
        let Pending::Casting(c) = *self.obs.shown().pending() else {
            return None;
        };
        let CastStep::Modes(picks) = c.step else {
            return None;
        };
        let modal = self.obs.stack().last()?.ability_in(self.t)?.modes()?;
        (modal.choose.budget != 0).then_some((modal, picks))
    }
}
