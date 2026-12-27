// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrashing Mossdog {3}{G}
//! Creature — Plant Dog, 3/3
//!
//! Reach (This creature can block creatures with flying.)
//! Scavenge {4}{G}{G} ({4}{G}{G}, Exile this card from your graveyard: Put a number of +1/+1
//! counters equal to this card's power on target creature. Scavenge only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrashingMossdog
    .keywords(Keywords::REACH)
    .abilities(&[Ability::scavenge(mana("{4}{G}{G}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
