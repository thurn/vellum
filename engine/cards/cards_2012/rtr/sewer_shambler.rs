// Generated from the card store by `just card header`: notes go below the end marker.
//! Sewer Shambler {2}{B}
//! Creature — Zombie, 2/1
//!
//! Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
//! Scavenge {2}{B} ({2}{B}, Exile this card from your graveyard: Put a number of +1/+1 counters
//! equal to this card's power on target creature. Scavenge only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SewerShambler
    .keywords(Keywords::SWAMPWALK)
    .abilities(&[Ability::scavenge(mana("{2}{B}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
