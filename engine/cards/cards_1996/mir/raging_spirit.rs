// Generated from the card store by `just card header`: notes go below the end marker.
//! Raging Spirit {3}{R}
//! Creature — Spirit, 3/3
//!
//! {2}: This creature becomes colorless until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RagingSpirit
    .abilities(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::SetColors(Colors::NONE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
