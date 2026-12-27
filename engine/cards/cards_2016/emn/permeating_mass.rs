// Generated from the card store by `just card header`: notes go below the end marker.
//! Permeating Mass {G}
//! Creature — Spirit, 1/3
//!
//! Whenever this creature deals combat damage to a creature, that creature becomes a copy of this
//! creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PermeatingMass
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&become_copy(
            that_card(),
            this(),
            Duration::Indefinite,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
