//! What an instruction that deals damage makes each player lose in all, which is one life loss
//! for the abilities that trigger on losing life.
//!
//! Implements: none. The combat damage module declares the rules of dealing damage at once.

use crate::card::Stop;
use crate::combat::life_lost;
use crate::fixed::Full;
use crate::interpret::Run;
use crate::layout::{Layout, PerPlayer};
use crate::state::ObjectRef;
use vellum_card::DamageInstruction;

impl<L: Layout> Run<'_, '_, L> {
    /// Keeps how many counters a distribution put on each permanent that got any, for the
    /// instruction after it ([`vellum_card::KeywordEffect::DelayForCountersPut`]).
    #[cold]
    pub(crate) fn note_counters_put(&mut self, put: Vec<(ObjectRef<L>, L::Count)>) {
        self.registers.counters_put = put;
    }

    /// Before an instruction deals damage: in a game with a trigger on losing life, has what each
    /// source deals be part of one total, which [`Run::match_life_lost`] matches
    /// ([`life_lost::sum`]).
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

    /// Deals the damage of an instruction with no source but the ability's own, within one
    /// life-lost window.
    pub(super) fn damage_in_one_window(
        &mut self,
        effect: &vellum_card::Effect,
    ) -> Result<crate::interpret::Outcome<L>, Stop> {
        use crate::combat::damage;
        use vellum_card::Effect;
        let lost = self.sum_life_lost();
        let dealt = if let Effect::DealDamage { to, amount } = *effect {
            damage::instruction(self, to, amount)?
        } else if let Effect::Damage(DamageInstruction::DealDamageToPlayerOrPlaneswalker {
            player,
            amount,
        }) = *effect
        {
            damage::or_planeswalker::instruction(self, player, amount)?
        } else if let Effect::Damage(DamageInstruction::DealDamageToEach { to, amount }) = *effect {
            damage::split::to_each(self, to, amount)?
        } else if let Effect::Damage(DamageInstruction::DealDamageSplit { from, parts }) = *effect {
            damage::split::instruction(self, from, parts)?
        } else if let Effect::Damage(DamageInstruction::DamageTargetAndCreatures {
            index,
            primary,
            others,
        }) = *effect
        {
            damage::split::target_and_creatures(self, index, primary, others)?
        } else {
            unreachable!("only damage effects call damage_in_one_window")
        };
        self.match_life_lost(lost)?;
        Ok(dealt)
    }
}
