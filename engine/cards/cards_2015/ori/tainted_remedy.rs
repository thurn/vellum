// Generated from the card store by `just card header`: notes go below the end marker.
//! Tainted Remedy {2}{B}
//! Enchantment
//!
//! If an opponent would gain life, that player loses that much life instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TaintedRemedy
    .abilities(&[Ability::replacing(&Replacement::lose_instead_of_gain(
        Players::EachOpponent,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
