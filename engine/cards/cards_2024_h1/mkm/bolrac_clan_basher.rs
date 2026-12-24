// Generated from the card store by `just card header`: notes go below the end marker.
//! Bolrac-Clan Basher {4}{R}{R}
//! Creature — Cyclops Warrior, 3/2
//!
//! Double strike, trample
//! Disguise {3}{R}{R} (You may cast this card face down for {3} as a 2/2 creature with ward {2}.
//! Turn it face up any time for its disguise cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BolracClanBasher
    .keywords(Keywords::DOUBLE_STRIKE.union(Keywords::TRAMPLE))
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{3}{R}{R}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
