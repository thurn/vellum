// Generated from the card store by `just card header`: notes go below the end marker.
//! Slitherhead {B/G}
//! Creature — Plant Zombie, 1/1
//!
//! Scavenge {0} ({0}, Exile this card from your graveyard: Put a number of +1/+1 counters equal to
//! this card's power on target creature. Scavenge only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Slitherhead
    .abilities(&[Ability::scavenge(mana("{0}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
