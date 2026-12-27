//! Definitions of power and toughness read from the highest life total among players, which
//! keep a negative value.
//!
//! Implements: none. Evaluates one definition of the parent module's (see CR 604.3).

use vellum_card::{Amount, Players};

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
/// among players, half of it, or a number minus it.
pub(crate) const fn reads(amount: &Amount) -> bool {
    match amount {
        Amount::Half { of: highest, .. } | Amount::Difference(Amount::Fixed(_), highest) => {
            highest_life(highest).is_some()
        }
        highest => highest_life(highest).is_some(),
    }
}

/// Whether `amount` depends on who "you" are: Malignus's "the highest life total among your
/// opponents" does.
pub const fn reads_opponents_life(amount: &Amount) -> bool {
    let highest = match amount {
        Amount::Half { of, .. } | Amount::Difference(_, of) => *of,
        highest => highest,
    };
    matches!(highest_life(highest), Some(Players::EachOpponent))
}

impl<L: Layout> State<L> {
    /// `amount` as a definition of power or toughness reads it for `you` where the result can be
    /// below zero: Scourge of the Skyclaves's "20 minus the highest life total among players" is
    /// -5 while a player has 25 life, and Malignus's "half the highest life total among your
    /// opponents, rounded up" is -1 while the only opponent has -3 (see CR 107.1b). `None` for
    /// any other amount, which is never negative.
    pub fn signed_definition(&self, amount: &Amount, you: Option<Seat>) -> Option<i64> {
        match *amount {
            Amount::Half { of, round_up } => {
                let whole = self.highest_life(of, you)?;
                Some(whole.saturating_add(i64::from(round_up)).div_euclid(2))
            }
            Amount::Difference(&Amount::Fixed(from), highest) => {
                Some(i64::from(from).saturating_sub(self.highest_life(highest, you)?))
            }
            ref highest => self.highest_life(highest, you),
        }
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
