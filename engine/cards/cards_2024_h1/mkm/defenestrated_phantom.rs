// Generated from the card store by `just card header`: notes go below the end marker.
//! Defenestrated Phantom {4}{W}{W}
//! Creature — Spirit, 4/3
//!
//! Flying
//! Disguise {4}{W} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn
//! it face up any time for its disguise cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefenestratedPhantom
    .keywords(Keywords::FLYING)
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{4}{W}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
