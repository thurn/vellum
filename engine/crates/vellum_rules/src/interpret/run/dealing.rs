//! What an instruction that deals damage makes each player lose in all, for an ability that asks
//! who lost exactly so much life.
//!
//! Implements: none. The combat damage module declares the rules of dealing damage at once.

use crate::combat::life_lost;
use crate::fixed::Full;
use crate::interpret::Run;
use crate::layout::{Layout, PerPlayer};

impl<L: Layout> Run<'_, '_, L> {
    /// Before an instruction deals damage: in a game with an ability that asks who lost exactly so
    /// much life, has what each source deals be part of one total, which
    /// [`Run::match_life_lost`] matches ([`life_lost::sum`]).
    pub(crate) fn sum_life_lost(&mut self) -> Option<PerPlayer<L, L::Count>> {
        life_lost::sum(self.game.state, self.game.table)
    }

    /// Ends what [`Run::sum_life_lost`] began, once all the damage is dealt.
    pub(crate) fn match_life_lost(
        &mut self,
        before: Option<PerPlayer<L, L::Count>>,
    ) -> Result<(), Full> {
        life_lost::matched_in_all(self.game.state, self.game.table, before)
    }

    /// Runs [`crate::combat::damage::split::instruction`] or
    /// [`crate::combat::damage::split::target_and_creatures`] within one life-lost window.
    pub(super) fn split_damage(
        &mut self,
        effect: &vellum_card::Effect,
    ) -> Result<crate::interpret::Outcome<L>, Full> {
        let lost = self.sum_life_lost();
        let dealt = if let vellum_card::Effect::DealDamageSplit { from, parts } = *effect {
            crate::combat::damage::split::instruction(self, from, parts)?
        } else if let vellum_card::Effect::DamageTargetAndCreatures {
            index,
            primary,
            others,
        } = *effect
        {
            crate::combat::damage::split::target_and_creatures(self, index, primary, others)?
        } else {
            unreachable!("only split damage effects call split_damage")
        };
        self.match_life_lost(lost)?;
        Ok(dealt)
    }
}
