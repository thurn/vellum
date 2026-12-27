// Generated from the card store by `just card header`: notes go below the end marker.
//! Zanikev Locust {5}{B}
//! Creature — Insect, 3/3
//!
//! Flying
//! Scavenge {2}{B}{B} ({2}{B}{B}, Exile this card from your graveyard: Put a number of +1/+1
//! counters equal to this card's power on target creature. Scavenge only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZanikevLocust
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::scavenge(mana("{2}{B}{B}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
