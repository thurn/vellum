//! Which two adjacent instructions are written together.

use super::super::Ctx;
use crate::effect::Effect;

impl Ctx {
    /// Renders two adjacent instructions when their combined wording depends on both.
    pub(super) fn join_pair(
        &mut self,
        previous: Option<&Effect>,
        effect: &Effect,
        next: &Effect,
    ) -> Option<String> {
        self.hidden_put(effect, next)
            .or_else(|| self.chosen_attach(effect, next))
            .or_else(|| self.chapter_self_return(effect, next))
            .or_else(|| self.any_number_and(effect, next))
            .or_else(|| self.up_to_total_returned(effect, next))
            .or_else(|| self.one_sacrificed(effect, next))
            .or_else(|| self.chosen_put(previous, effect, next))
            .or_else(|| self.chosen_hand_from_among(previous, effect, next))
            .or_else(|| self.chosen_exile(effect, next))
            .or_else(|| self.up_to_one_exiled(effect, next))
            .or_else(|| self.exiled_card_put_into_graveyard(effect, next))
            .or_else(|| self.exile_two_targets(effect, next))
            .or_else(|| self.chosen_return_to_hand(effect, next))
            .or_else(|| self.chosen_at_random(effect, next))
            .or_else(|| self.chosen_put_on_top(effect, next))
            .or_else(|| self.chosen_and_graveyard_exiled(effect, next))
            .or_else(|| self.discard_up_to_then_draw(effect, next))
            .or_else(|| self.revealed_hand_discard_all(effect, next))
            .or_else(|| self.grant_hexproof_together(effect, next))
            .or_else(|| self.shuffle_then_mill(effect, next))
            .or_else(|| self.counter_on_one_of_targets(effect, next))
            .or_else(|| self.chosen_then_countered(effect, next))
            .or_else(|| super::chosen::exiled_from_graveyard_with_counter(effect, next))
            .or_else(|| self.this_way_pair(effect, next))
    }
}
