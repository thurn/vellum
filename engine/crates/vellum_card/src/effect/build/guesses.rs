//! Guesses that another player makes about what the controller chose in secret.

use crate::effect::{Amount, ChoiceEffect, Comparison, Condition, Effect, Players};

/// [`ChoiceEffect::GuessAbove`]: "[player] guesses whether that card's mana value is greater than
/// [over]". An [`if_then`](super::if_then) on [`Condition::Did`] after it reads "if they guessed
/// wrong" and acts on the chosen card as [`crate::Objects::Those`].
pub const fn guess_mana_value_above(player: Players, over: &'static Amount) -> Effect {
    Effect::Choice(ChoiceEffect::GuessAbove { player, over })
}

/// [`ChoiceEffect::GuessUnused`]: "secretly choose a number between `first` and `last` that hasn't
/// been chosen. If you do, an opponent guesses which number you chose, then you reveal the number
/// you chose." What the guess leads to follows it as [`if_guessed`].
pub const fn guess_unused_number(first: u8, last: u8) -> Effect {
    Effect::Choice(ChoiceEffect::GuessUnused { first, last })
}

/// "If they guessed wrong, `wrong`. If they guessed right, `right`.", after
/// [`guess_unused_number`]: an [`if_else`](super::if_else) on [`Condition::Did`], in whose
/// instructions [`Players::ClashOpponent`] is the player who guessed and [`Amount::ThatMany`] the
/// number they guessed. Neither happens where no number was left to choose, so nobody guessed.
pub const fn if_guessed(which: &'static Effect) -> Effect {
    Effect::If {
        condition: Condition::Compare(Amount::ThatMany, Comparison::AtLeast, Amount::Fixed(1)),
        then: which,
        otherwise: None,
    }
}
