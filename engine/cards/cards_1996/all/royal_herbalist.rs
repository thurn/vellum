// Generated from the card store by `just card header`: notes go below the end marker.
//! Royal Herbalist {W}
//! Creature — Human Cleric, 1/1
//!
//! {2}, Exile the top card of your library: You gain 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoyalHerbalist
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::ExileTop(1)]))
            .effect(&gain_life(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
