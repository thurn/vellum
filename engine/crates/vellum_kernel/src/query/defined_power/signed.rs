//! Definitions of power and toughness that keep a negative value.
//!
//! Implements: none. Evaluates one definition of the parent module's (see CR 604.3).

use vellum_card::{Amount, Players};

use crate::layout::{Layout, Number as _};
use crate::state::State;

/// The number "[n] minus the highest life total among players" subtracts from, if `amount`
/// says that.
pub(crate) const fn less_highest_life(amount: &Amount) -> Option<u8> {
    if let Amount::Difference(
        &Amount::Fixed(from),
        &Amount::Most(Players::EachPlayer, &Amount::Life(Players::You)),
    ) = *amount
    {
        Some(from)
    } else {
        None
    }
}

impl<L: Layout> State<L> {
    /// `amount` as a definition of power or toughness reads it where the result can be below
    /// zero: Scourge of the Skyclaves's "20 minus the highest life total among players" is -5
    /// while a player has 25 life (see CR 107.1b). `None` for any other amount, which is never
    /// negative.
    pub fn signed_definition(&self, amount: &Amount) -> Option<i64> {
        let from = less_highest_life(amount)?;
        let highest = (self.players().in_seat_order())
            .map(|player| self.player(player).life().to_i64())
            .max()
            .unwrap_or(0);
        Some(i64::from(from).saturating_sub(highest))
    }
}
