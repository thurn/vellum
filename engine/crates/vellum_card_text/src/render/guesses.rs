//! Guesses that another player makes about what the controller chose in secret, and what follows
//! from a right or a wrong one.

use super::Ctx;
use super::clauses::prefix;
use crate::effect::{Amount, ChoiceEffect, Comparison, Condition, Effect, Players};

/// "Secretly choose a number between 1 and 5 that hasn't been chosen. If you do, an opponent
/// guesses which number you chose, then you reveal the number you chose."
pub(super) fn unused_number(first: u8, last: u8) -> String {
    format!(
        "secretly choose a number between {first} and {last} that hasn't been chosen. If you do, an \
         opponent guesses which number you chose, then you reveal the number you chose"
    )
}

/// Whether the instruction `previous` had a player guess whom the text then calls "they".
pub(super) fn guessed_by_them(previous: Option<&Effect>) -> bool {
    matches!(
        previous,
        Some(Effect::Choice(
            ChoiceEffect::GuessAbove { .. } | ChoiceEffect::GuessUnused { .. }
        ))
    )
}

impl Ctx {
    /// "Defending player guesses whether that card's mana value is greater than the number of
    /// artifacts you control."
    pub(super) fn guess_above(&mut self, player: Players, over: Amount) -> String {
        let who = self.player(player);
        let verb = if player == Players::You {
            "guess"
        } else {
            "guesses"
        };
        let over = self.amount(over);
        format!("{who} {verb} whether that card's mana value is greater than {over}")
    }

    /// The two ways a guessed number can go: "if they guessed wrong, ... If they guessed right, ...".
    pub(super) fn after_guess(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
        previous: Option<&Effect>,
    ) -> Option<Vec<String>> {
        if let Some(Effect::Choice(ChoiceEffect::GuessUnused { .. })) = previous
            && let Condition::Compare(Amount::ThatMany, Comparison::AtLeast, Amount::Fixed(1)) =
                condition
            && otherwise.is_none()
            && let Effect::If {
                condition: Condition::Did,
                then: wrong,
                otherwise: Some(right),
            } = then
        {
            let mut clauses = self.guessed_wrong(wrong);
            prefix(&mut clauses, "if they guessed wrong, ");
            let mut more = self.effect(right);
            prefix(&mut more, "if they guessed right, ");
            clauses.extend(more);
            return Some(clauses);
        }
        None
    }

    /// What follows a wrong guess: "they lose life equal to the number they guessed and you draw a
    /// card."
    fn guessed_wrong(&mut self, effect: &Effect) -> Vec<String> {
        if let Effect::Sequence(
            [
                Effect::LoseLife {
                    player: Players::ClashOpponent,
                    amount: Amount::ThatMany,
                },
                rest @ ..,
            ],
        ) = effect
        {
            self.state_you = true;
            let rest: Vec<String> = rest.iter().flat_map(|next| self.effect(next)).collect();
            self.state_you = false;
            let lose = "they lose life equal to the number they guessed";
            return vec![format!("{lose} and {}", rest.join(". "))];
        }
        self.effect(effect)
    }
}
