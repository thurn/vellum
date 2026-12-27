// Generated from the card store by `just card header`: notes go below the end marker.
//! Sluiceway Scorpion {2}{B}{G}
//! Creature — Scorpion, 2/2
//!
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! Scavenge {1}{B}{G} ({1}{B}{G}, Exile this card from your graveyard: Put a number of +1/+1
//! counters equal to this card's power on target creature. Scavenge only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SluicewayScorpion
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::scavenge(mana("{1}{B}{G}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
