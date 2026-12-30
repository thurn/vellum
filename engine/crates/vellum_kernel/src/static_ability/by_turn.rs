//! Definitions of power and toughness that say one amount during a player's turn and another during
//! the other turns: "During your turn, its power and toughness are each equal to 2 plus the number of
//! Swamps your opponents control. During turns other than yours, they are each 2."
//!
//! Implements: none. Reads the amounts of the parent module's characteristic-defining abilities.

use vellum_card::{Amount, Condition, Players};

use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;

/// The amount during your turn and the one during every other turn, if `amount` is such a choice.
/// The beginning of a turn marks the layer results stale while a permanent reads one
/// ([`super::Inputs::TURN`]).
pub const fn by_turn(amount: &Amount) -> Option<[&'static Amount; 2]> {
    if let Amount::If {
        condition: Condition::TurnOf(Players::You),
        then,
        otherwise,
    } = *amount
    {
        Some([then, otherwise])
    } else {
        None
    }
}

/// Each amount that `amount` may be: itself, or both of the two between which the turn chooses.
pub(super) fn alternatives(amount: &Amount) -> impl Iterator<Item = &Amount> {
    let [first, second] = match by_turn(amount) {
        Some([then, otherwise]) => [Some(then), Some(otherwise)],
        None => [Some(amount), None],
    };
    [first, second].into_iter().flatten()
}

impl<L: Layout> State<L> {
    /// `amount` as this turn has it for `you`, the controller of the permanent whose power it
    /// defines or the owner of the card elsewhere: one of the two of [`by_turn`], or itself. A card
    /// that nobody owns has no turn of its own.
    #[inline]
    pub fn amount_this_turn<'a>(&self, amount: &'a Amount, you: Option<Seat>) -> &'a Amount {
        match by_turn(amount) {
            Some([then, otherwise]) => {
                if you == Some(self.turn().active()) {
                    then
                } else {
                    otherwise
                }
            }
            None => amount,
        }
    }
}
