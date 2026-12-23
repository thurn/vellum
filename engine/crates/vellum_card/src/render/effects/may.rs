//! What an instruction that a player may carry out says: "you may draw a card", "that player
//! may ...", "target opponent may have you create ...".

use super::super::Ctx;
use super::super::clauses::prefix;
use crate::effect::{Effect, Players};

impl Ctx {
    /// "You may draw a card", or "you may have target player draw a card" where the
    /// instruction's own clause did not take the "may".
    pub(super) fn may(&mut self, player: Players, effect: &Effect) -> Vec<String> {
        self.may = true;
        let mut clauses = self.effect(effect);
        if std::mem::take(&mut self.may) {
            let who = self.player(player);
            prefix(&mut clauses, &format!("{who} may have "));
        } else if player != Players::You
            && matches!(
                effect,
                Effect::CreateTokens {
                    player: Players::You,
                    ..
                }
            )
            && let Some(first) = clauses.first_mut()
            && let Some(rest) = first.strip_prefix("you may ")
        {
            // Another player chooses whether you do it: "target opponent may have you create
            // two Lander tokens".
            *first = format!("{} may have you {rest}", self.player(player));
        } else if player != Players::You
            && let Some(first) = clauses.first_mut()
            && first.starts_with("you may ")
        {
            // Another player chooses whether an instruction that names no player happens: "that
            // player may put a +1/+1 counter on this creature".
            first.replace_range(.."you".len(), &self.player(player));
        } else if player == Players::You
            && let Some(subject) = super::super::clauses::subject_of(effect)
            && subject != Players::You
        {
            // The clause took the "may" for its own player, who does not choose: "you may have
            // target player discard a card".
            if let Some(first) = clauses.first_mut()
                && let Some((who, rest)) = first.split_once(" may ")
            {
                *first = format!("you may have {who} {rest}");
            }
        }
        clauses
    }
}
