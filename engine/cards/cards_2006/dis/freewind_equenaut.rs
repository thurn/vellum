// Generated from the card store by `just card header`: notes go below the end marker.
//! Freewind Equenaut {2}{W}
//! Creature — Human Archer, 2/2
//!
//! Flying
//! As long as this creature is enchanted, it has "{T}: This creature deals 2 damage to target
//! attacking or blocking creature."
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FreewindEquenaut.keywords(Keywords::FLYING).card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
