// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphere of Truth {3}{W}
//! Enchantment
//!
//! If a white source would deal damage to you, prevent 2 of that damage.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Damage a white source would deal to you.
static WHITE_TO_YOU: DamageMatch = DamageMatch {
    source: Filter::Colors(Colors::WHITE),
    to: Some(Recipients::Players(Players::You)),
    combat: None,
};

pub static CARD: CardDef = Printed::SphereOfTruth
    .abilities(&[Ability::replacing(&Replacement::prevents_some_damage(
        &WHITE_TO_YOU,
        2,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
