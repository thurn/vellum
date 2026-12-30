//! "Exile a card from your hand face down. You may look at that card for as long as it remains
//! exiled." And "exile two cards from your hand".

use super::super::{Ctx, words};
use crate::effect::{Amount, Effect, Objects, PickLimit};
use crate::filter::Filter;
use crate::{FaceDownEffect, KeywordEffect, Zone};

impl Ctx {
    /// "Exile a card from your hand face down. You may look at that card for as long as it remains
    /// exiled": a player chooses the card from their own hand
    /// ([`FaceDownEffect::ExileFaceDownLinkedSeenBy`]).
    pub(super) fn chosen_exile_face_down(
        &mut self,
        choose: &Effect,
        exile: &KeywordEffect,
    ) -> Option<String> {
        let KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDownLinkedSeenBy {
            cards: Objects::Those,
            viewer,
        }) = *exile
        else {
            return None;
        };
        let exiled = self.chosen_exile(choose, &Effect::Exile(Objects::Those))?;
        let look = self.may_look_at_exiled(viewer, ("that card", "it remains"));
        Some(format!("{exiled} face down. {}", words::capitalized(&look)))
    }

    /// "Target opponent exiles two cards from their hand": the player chooses exactly that many
    /// cards from their own hand, or all there are, and they are exiled.
    pub(super) fn chosen_cards_exiled(
        &mut self,
        choose: &Effect,
        exile: &Effect,
    ) -> Option<String> {
        if !exiles_chosen_cards(choose, exile) {
            return None;
        }
        let &Effect::ChooseCards { player, count, .. } = choose else {
            return None;
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        Some(self.clause(player, ("exile", "exiles"), |ctx| {
            let cards = ctx.count_of(count, "a card", "cards");
            format!("{cards} from {} hand", ctx.possessive(player))
        }))
    }
}

/// Whether a player chooses a printed number of cards from their own hand, exactly that many or all there
/// are, and the next instruction exiles them.
pub(super) fn exiles_chosen_cards(choose: &Effect, exile: &Effect) -> bool {
    matches!(
        (choose, exile),
        (
            Effect::ChooseCards {
                player,
                among: Objects::InZoneOf {
                    zone: Zone::Hand,
                    players,
                    filter: Filter::Any,
                },
                count: Amount::Fixed(_),
                limit: PickLimit::Exactly,
                ..
            },
            Effect::Exile(Objects::Those),
        ) if player == *players
    )
}
