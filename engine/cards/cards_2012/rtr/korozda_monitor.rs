// Generated from the card store by `just card header`: notes go below the end marker.
//! Korozda Monitor {2}{G}{G}
//! Creature — Lizard, 3/3
//!
//! Trample
//! Scavenge {5}{G}{G} ({5}{G}{G}, Exile this card from your graveyard: Put a number of +1/+1
//! counters equal to this card's power on target creature. Scavenge only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KorozdaMonitor
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::scavenge(mana("{5}{G}{G}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
