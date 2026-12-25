// Generated from the card store by `just card header`: notes go below the end marker.
//! Voidwing Hybrid {U}{B}
//! Creature — Phyrexian Bat, 2/1
//!
//! Flying
//! Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
//! When you proliferate, return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoidwingHybrid
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::toxic(1),
        Ability::triggered(&Trigger::proliferates(Players::You))
            .in_zones(ZoneSet::GRAVEYARD)
            .effect(&return_to_hand(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
