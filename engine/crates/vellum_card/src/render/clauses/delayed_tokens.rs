//! Clauses for a delayed ability that names the tokens the instruction before it created.

use super::super::Ctx;
use crate::effect::{Amount, Effect, Objects};

impl Ctx {
    /// The delayed ability after tokens were made, "sacrifice those tokens at the beginning of
    /// your next end step", or `None` for any other pair of instructions.
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "only token instructions are read"
    )]
    pub(in crate::render) fn delayed_for_made_tokens(
        &mut self,
        previous: Option<&Effect>,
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
        match previous? {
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
            Effect::CreateCopies { count, .. } | Effect::CreateTokens { count, .. } => {
                Some(self.delay_for_tokens(*ability, *count))
            }
            // "For each opponent, create a token ... sacrifice those tokens": one for each.
            Effect::ForEachPlayer {
                effect: Effect::CreateCopies { .. } | Effect::CreateTokens { .. },
                ..
            } => Some(self.delay_for_tokens(*ability, Amount::X)),
            _ => None,
        }
    }
}
