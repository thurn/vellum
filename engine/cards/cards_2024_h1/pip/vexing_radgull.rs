// Generated from the card store by `just card header`: notes go below the end marker.
//! Vexing Radgull {1}{U}
//! Creature — Bird Mutant, 1/2
//!
//! Flying
//! Whenever this creature deals combat damage to a player, that player gets two rad counters if
//! they don't have any rad counters. Otherwise, proliferate. (Choose any number of permanents
//! and/or players, then give each another counter of each kind already there.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VexingRadgull.keywords(Keywords::FLYING).card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
