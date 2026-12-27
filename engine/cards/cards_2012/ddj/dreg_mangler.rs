// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreg Mangler {1}{B}{G}
//! Creature — Plant Zombie, 3/3
//!
//! Haste
//! Scavenge {3}{B}{G} ({3}{B}{G}, Exile this card from your graveyard: Put a number of +1/+1
//! counters equal to this card's power on target creature. Scavenge only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DregMangler
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::scavenge(mana("{3}{B}{G}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
