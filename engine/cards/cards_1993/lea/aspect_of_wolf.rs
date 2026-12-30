// Generated from the card store by `just card header`: notes go below the end marker.
//! Aspect of Wolf {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +X/+Y, where X is half the number of Forests you control, rounded down,
//! and Y is half the number of Forests you control, rounded up.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AspectOfWolf
    .abilities(&[Ability::spell().target(&TargetSpec::creature())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
