// Generated from the card store by `just card header`: notes go below the end marker.
//! Smoke Spirits' Aid {X}{R}
//! Sorcery
//!
//! For each of up to X target creatures, create a red Aura enchantment token named Smoke Blessing
//! attached to that creature. Those tokens have enchant creature and "When enchanted creature dies,
//! it deals 1 damage to its controller and you create a Treasure token."
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmokeSpiritsAid.card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
