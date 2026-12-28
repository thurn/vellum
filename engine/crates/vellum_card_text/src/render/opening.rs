//! Templates for an action from an opening hand ([`crate::Ability::opening_hand`]): "If this
//! card is in your opening hand, you may begin the game with it on the battlefield" and "You
//! may reveal this card from your opening hand. If you do, ..." (CR 103.6a, CR 103.6b), and for
//! one taken any time its player could mulligan (CR 103.5b).

use super::Ctx;
use super::abilities::sentences;
use super::words::uncapitalized;
use crate::ability::{Ability, OpeningHand};
use crate::effect::{Effect, Objects};

impl Ctx {
    /// The paragraph of an ability that acts from a hand before the first turn: from the hand a
    /// player keeps, or any time they could mulligan.
    pub(super) fn hand_action(&mut self, ability: &Ability) -> Option<String> {
        if let Some(action) = ability.mulligan_action() {
            let clauses = self.effect(action);
            return Some(format!(
                "Any time you could mulligan and this card is in your hand, you may {}",
                uncapitalized(&sentences(&clauses))
            ));
        }
        ability
            .opening_hand_action()
            .map(|opening| self.opening_hand(opening))
    }

    /// The paragraph of an action from an opening hand. Its first instruction says what the
    /// action is: the card put onto the battlefield, or revealed. The instructions after it
    /// happen only when the player takes the action, and say so with "If you do".
    pub(super) fn opening_hand(&mut self, opening: OpeningHand) -> String {
        let (first, rest): (&Effect, &[Effect]) =
            if let Effect::Sequence([first, rest @ ..]) = opening.action {
                (first, rest)
            } else {
                (opening.action, &[])
            };
        let condition = opening.only_if.map(|c| self.condition(*c));
        let action = if let (Effect::Reveal(Objects::This), None) = (first, &condition) {
            "You may reveal this card from your opening hand.".to_owned()
        } else if let Effect::PutOntoBattlefield(onto) = first
            && onto.objects == Objects::This
            && onto.counters_if.is_none()
        {
            let counters = if onto.counters.is_empty() {
                String::new()
            } else {
                format!(" with {} on it", self.arrival_counters(onto.counters))
            };
            match condition {
                // "If this card is in your opening hand and you're not the starting player, you
                // may begin the game with this card on the battlefield".
                Some(condition) => format!(
                    "If this card is in your opening hand and {condition}, you may begin the game \
                     with this card on the battlefield{counters}."
                ),
                None => format!(
                    "If this card is in your opening hand, you may begin the game with it on the \
                     battlefield{counters}."
                ),
            }
        } else {
            let clauses = self.effect(opening.action);
            let condition = condition.map_or_else(String::new, |c| format!(" and {c}"));
            return format!(
                "If this card is in your opening hand{condition}, you may {}",
                uncapitalized(&sentences(&clauses))
            );
        };
        if rest.is_empty() {
            return action;
        }
        let rest = match rest {
            [one] => self.effect(one),
            more => self.effect(&Effect::Sequence(more)),
        };
        // Before the first turn, a player's next upkeep or main phase is their first, as
        // Devourer of Destiny's "at the beginning of your first upkeep" says, and so is the next
        // spell they cast.
        let rest = sentences(&rest)
            .replace("your next first main phase", "your first main phase")
            .replace("your next ", "your first ")
            .replace(
                " next casts a spell,",
                " casts their first spell of the game,",
            );
        format!("{action} If you do, {}", uncapitalized(&rest))
    }
}
