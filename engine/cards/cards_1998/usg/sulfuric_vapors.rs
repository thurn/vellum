// Generated from the card store by `just card header`: notes go below the end marker.
//! Sulfuric Vapors {3}{R}
//! Enchantment
//!
//! If a red spell would deal damage to a permanent or player, it deals that much damage plus 1 to
//! that permanent or player instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SulfuricVapors
    .abilities(&[Ability::replacing(&damage_plus(
        &DamageMatch {
            source: Filter::All(&[Filter::Colors(Colors::RED), Filter::InZone(Zone::Stack)]),
            to: None,
            combat: None,
        },
        1,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
