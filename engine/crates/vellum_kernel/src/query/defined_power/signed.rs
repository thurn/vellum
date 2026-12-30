//! Definitions of power and toughness read from the highest life total among players, which
//! keep a negative value.
//!
//! Implements: none. Evaluates one definition of the parent module's (see CR 604.3).

use vellum_card::{Amount, ChosenKind, Players};

use crate::chosen::ChosenValue;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::state::State;

/// Whose highest life total `amount` is, if it says "the highest life total among" players.
const fn highest_life(amount: &Amount) -> Option<Players> {
    if let Amount::Most(
        players @ (Players::EachPlayer | Players::EachOpponent),
        &Amount::Life(Players::You),
    ) = *amount
    {
        Some(players)
    } else {
        None
    }
}

/// Whether `amount` is a definition [`State::signed_definition`] reads: the highest life total
/// among players, half of it, or a number or your life total minus it. Or one that
/// [`State::chosen_definition`] reads.
pub(crate) const fn reads(amount: &Amount) -> bool {
    if reads_chosen_number(amount) {
        return true;
    }
    let highest = if let Amount::Half { of, .. }
    | Amount::Difference(Amount::Fixed(_) | Amount::Life(Players::You), of) =
        amount
    {
        *of
    } else {
        amount
    };
    highest_life(highest).is_some()
}

/// The number that the chosen number is taken from, if `amount` is a number minus it: "its toughness
/// is equal to 7 minus that number".
const fn less_the_chosen_number(amount: &Amount) -> Option<u8> {
    if let Amount::Difference(&Amount::Fixed(from), &Amount::ChosenNumber) = *amount {
        Some(from)
    } else {
        None
    }
}

/// Whether `amount` is the chosen number, or a number minus it.
const fn reads_chosen_number(amount: &Amount) -> bool {
    matches!(amount, Amount::ChosenNumber) || less_the_chosen_number(amount).is_some()
}

/// Whether `amount` depends on who "you" are: Malignus's "the highest life total among your
/// opponents" does, and so does "your life total" minus it.
pub const fn reads_opponents_life(amount: &Amount) -> bool {
    let highest = if let Amount::Half { of, .. } | Amount::Difference(_, of) = amount {
        *of
    } else {
        amount
    };
    matches!(highest_life(highest), Some(Players::EachOpponent))
}

impl<L: Layout> State<L> {
    /// `amount` as a definition of power or toughness reads it for `you` where the result can be
    /// below zero: Scourge of the Skyclaves's "20 minus the highest life total among players" is
    /// -5 while a player has 25 life, and Malignus's "half the highest life total among your
    /// opponents, rounded up" is -1 while the only opponent has -3 (see CR 107.1b). Roiling Horror's
    /// "your life total minus the life total of an opponent with the most life" is -5 while you have
    /// 15 life and an opponent has 20. `None` for any other amount, which is never negative.
    pub fn signed_definition(&self, amount: &Amount, you: Option<Seat>) -> Option<i64> {
        if let Amount::Half { of, round_up } = *amount {
            let whole = self.highest_life(of, you)?;
            return Some(whole.saturating_add(i64::from(round_up)).div_euclid(2));
        }
        if let Amount::Difference(&Amount::Fixed(from), highest) = *amount {
            return Some(i64::from(from).saturating_sub(self.highest_life(highest, you)?));
        }
        if let Amount::Difference(&Amount::Life(Players::You), highest) = *amount {
            let highest = self.highest_life(highest, you)?;
            // see CR 108.4a: nobody's life total is read for a card that nobody owns.
            return Some(you.map_or(0, |you| {
                (self.player(you).life().to_i64()).saturating_sub(highest)
            }));
        }
        self.highest_life(amount, you)
    }

    /// `amount` as a definition of power or toughness reads it of the number that the permanent in
    /// `slot` last chose, or of 0 where it chose none, as in every other zone. `None` for any other
    /// amount.
    pub fn chosen_definition(&self, amount: &Amount, slot: Option<L::Slot>) -> Option<i64> {
        if !reads_chosen_number(amount) {
            return None;
        }
        let value = slot.and_then(|slot| self.chosen_of(slot, ChosenKind::ANY_NUMBER));
        let chosen = if let Some(ChosenValue::Number(n)) = value {
            i64::from(n)
        } else {
            0
        };
        Some(less_the_chosen_number(amount).map_or(chosen, |from| i64::from(from) - chosen))
    }

    /// The value of `amount` if it says "the highest life total among" players, and 0 among
    /// none, as for an object that nobody controls or owns.
    fn highest_life(&self, amount: &Amount, you: Option<Seat>) -> Option<i64> {
        let players = match (highest_life(amount)?, you) {
            (Players::EachOpponent, Some(you)) => self.opponents_of(you),
            (Players::EachOpponent, None) => return Some(0),
            _ => self.players(),
        };
        let highest = (players.in_seat_order())
            .map(|player| self.player(player).life().to_i64())
            .max();
        Some(highest.unwrap_or(0))
    }
}
