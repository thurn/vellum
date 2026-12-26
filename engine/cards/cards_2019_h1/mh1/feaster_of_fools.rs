// Generated from the card store by `just card header`: notes go below the end marker.
//! Feaster of Fools {4}{B}{B}
//! Creature — Demon, 3/3
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Flying
//! Devour 2 (As this creature enters, you may sacrifice any number of creatures. It enters with
//! twice that many +1/+1 counters on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeasterOfFools
    .keywords(Keywords::CONVOKE.union(Keywords::FLYING))
    .abilities(&[Ability::devour(2)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
