// Generated from the card store by `just card header`: notes go below the end marker.
//! Gratuitous Violence {2}{R}{R}{R}
//! Enchantment
//!
//! If a creature you control would deal damage to a permanent or player, it deals double that
//! damage instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GratuitousViolence
    .abilities(&[Ability::replacing(&damage_times(
        &DamageMatch {
            source: creature_you_control(),
            to: None,
            combat: None,
        },
        2,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
