// Generated from the card store by `just card header`: notes go below the end marker.
//! Gloom Surgeon {1}{B}
//! Creature — Spirit, 2/1
//!
//! If combat damage would be dealt to this creature, prevent that damage and exile that many cards
//! from the top of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GloomSurgeon
    .abilities(&[Ability::replacing(
        &Replacement::prevents_combat_damage_and_exiles_top(),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
