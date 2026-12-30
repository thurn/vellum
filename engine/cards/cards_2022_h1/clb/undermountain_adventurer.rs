// Generated from the card store by `just card header`: notes go below the end marker.
//! Undermountain Adventurer {3}{G}
//! Creature — Giant Warrior, 3/4
//!
//! Vigilance
//! When this creature enters, you take the initiative.
//! {T}: Add {G}{G}. If you've completed a dungeon, add six {G} instead.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndermountainAdventurer
    .keywords(Keywords::VIGILANCE)
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
