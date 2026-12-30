// Generated from the card store by `just card header`: notes go below the end marker.
//! Passageway Seer {3}{B}
//! Creature — Tiefling Warlock, 2/2
//!
//! Lifelink
//! When this creature enters, you take the initiative.
//! At the beginning of your end step, if you have the initiative, put a +1/+1 counter on this
//! creature.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PassagewaySeer.keywords(Keywords::LIFELINK).card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
