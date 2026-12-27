// Generated from the card store by `just card header`: notes go below the end marker.
//! Terrus Wurm {6}{B}
//! Creature — Zombie Wurm, 5/5
//!
//! Scavenge {6}{B} ({6}{B}, Exile this card from your graveyard: Put a number of +1/+1 counters
//! equal to this card's power on target creature. Scavenge only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerrusWurm
    .abilities(&[Ability::scavenge(mana("{6}{B}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
