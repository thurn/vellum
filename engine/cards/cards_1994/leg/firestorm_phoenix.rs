// Generated from the card store by `just card header`: notes go below the end marker.
//! Firestorm Phoenix {4}{R}{R}
//! Creature — Phoenix, 3/2
//!
//! Flying
//! If this creature would die, return it to its owner's hand instead. Until that player's next
//! turn, that player plays with that card revealed in their hand and can't play it.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirestormPhoenix
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(
        &Replacement::THIS_DIES_TO_HAND_UNPLAYABLE,
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
