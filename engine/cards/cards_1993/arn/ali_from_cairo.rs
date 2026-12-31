// Generated from the card store by `just card header`: notes go below the end marker.
//! Ali from Cairo {2}{R}{R}
//! Creature — Human, 0/1
//!
//! Damage that would reduce your life total to less than 1 reduces it to 1 instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AliFromCairo
    .abilities(&[Ability::replacing(&Replacement::damage_life_floor(1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
