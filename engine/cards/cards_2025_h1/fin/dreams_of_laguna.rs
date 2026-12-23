// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreams of Laguna {1}{U}
//! Instant
//!
//! Surveil 1, then draw a card. (To surveil 1, look at the top card of your library. You may put it
//! into your graveyard.)
//! Flashback {3}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamsOfLaguna
    .abilities(&[Ability::spell().effect(&sequence(&[surveil(you(), 1), draw(you(), 1)]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{U}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
