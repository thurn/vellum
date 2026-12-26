//! "Exile a card from your hand face down. You may look at that card for as long as it remains
//! exiled."

use super::super::{Ctx, words};
use crate::KeywordEffect;
use crate::effect::{Effect, Objects};

impl Ctx {
    /// "Exile a card from your hand face down. You may look at that card for as long as it remains
    /// exiled": a player chooses the card from their own hand
    /// ([`KeywordEffect::ExileFaceDownLinkedSeenBy`]).
    pub(super) fn chosen_exile_face_down(
        &mut self,
        choose: &Effect,
        exile: &KeywordEffect,
    ) -> Option<String> {
        let KeywordEffect::ExileFaceDownLinkedSeenBy {
            cards: Objects::Those,
            viewer,
        } = *exile
        else {
            return None;
        };
        let exiled = self.chosen_exile(choose, &Effect::Exile(Objects::Those))?;
        let look = self.may_look_at_exiled(viewer, ("that card", "it remains"));
        Some(format!("{exiled} face down. {}", words::capitalized(&look)))
    }
}
