// Generated from the card store by `just card header`: notes go below the end marker.
//! Boreal Outrider {2}{G}
//! Snow Creature — Elf Warrior, 3/2
//!
//! Whenever you cast a creature spell, if {S} of any of that spell's colors was spent to cast it,
//! that creature enters with an additional +1/+1 counter on it. ({S} is mana from a snow source.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorealOutrider
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, creature()))
            .only_if(&Condition::SpentSnowManaOfSpellsColor)
            .effect(&enters_with_additional(
                Objects::TriggeredOn,
                CounterKind::PlusOne,
                Amount::Fixed(1),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
