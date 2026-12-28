//! Clauses for a delayed ability that names the tokens the instruction before it created.

use super::super::Ctx;
use crate::effect::{Amount, Effect, Objects};

impl Ctx {
    /// The delayed ability after `made` made tokens, "sacrifice those tokens at the beginning
    /// of your next end step", or `None` for any other pair of instructions.
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "only token instructions are read"
    )]
    pub(in crate::render) fn delayed_for_made_tokens(
        &mut self,
        made: Option<&Effect>,
        effect: &Effect,
    ) -> Option<Vec<String>> {
        let Effect::Delay {
            ability,
            object: Some(Objects::Those),
            ..
        } = effect
        else {
            return None;
        };
        match made? {
            // "Whenever you play a land or cast a spell this way, ... Return the exiled cards to
            // their owner's hand": both abilities carry the cards an instruction before exiled.
            Effect::Delay {
                object: Some(Objects::Those),
                ..
            } => {
                self.carried_exiled = true;
                let clauses = self.delay(*ability, None, None);
                self.carried_exiled = false;
                Some(clauses)
            }
            // "For each ..., create a tapped and attacking token that's a copy of it. Exile those
            // tokens at end of combat."
            Effect::CreateCopies { of, .. } if super::super::copies::copies_each_exiled(*of) => {
                let mut clauses = self.delay_for_tokens(*ability, Amount::X);
                if let Some(first) = clauses.first_mut() {
                    *first = first.replacen(" them ", " those tokens ", 1);
                }
                Some(clauses)
            }
            // After a copy "that's tapped and attacking", "it" could be the creature copied,
            // so Oracle says "the token": "Exile the token at end of combat."
            Effect::CreateCopies {
                count,
                arrival:
                    crate::Arrival {
                        attacking: Some(_), ..
                    },
                ..
            } => {
                self.carried_the_tokens = true;
                let clauses = self.delay_for_tokens(*ability, *count);
                self.carried_the_tokens = false;
                Some(clauses)
            }
            // Nor is "it" the token that attacks beside the creature whose size it has.
            Effect::Bring(crate::Bring::TokenWithSizeArriving { .. }) => {
                self.carried_the_tokens = true;
                let clauses = self.delay_for_tokens(*ability, Amount::Fixed(1));
                self.carried_the_tokens = false;
                Some(clauses)
            }
            Effect::CreateCopies { count, .. } | Effect::CreateTokens { count, .. } => {
                Some(self.delay_for_tokens(*ability, *count))
            }
            // "For each opponent, create a token ... sacrifice those tokens": one for each.
            Effect::ForEachPlayer {
                effect: Effect::CreateCopies { .. } | Effect::CreateTokens { .. },
                ..
            }
            | Effect::ForEachObject {
                effect: Effect::CreateCopies { .. } | Effect::CreateTokens { .. },
                ..
            } => Some(self.delay_for_tokens(*ability, Amount::X)),
            _ => None,
        }
    }
}
