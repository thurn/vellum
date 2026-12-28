// Generated from the card store by `just card header`: notes go below the end marker.
//! Chant of Vitu-Ghazi {6}{W}{W}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Prevent all damage that would be dealt by creatures this turn. You gain life equal to the damage
//! prevented this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChantOfVituGhazi
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell().effect(&prevent_all_damage_by_and_gain_life(creature()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
