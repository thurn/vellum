// Generated from the card store by `just card header`: notes go below the end marker.
//! Reaver Drone {B}
//! Creature — Eldrazi Drone, 2/1
//!
//! Devoid (This card has no color.)
//! At the beginning of your upkeep, you lose 1 life unless you control another colorless creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ANOTHER_COLORLESS_CREATURE: Objects = Objects::Other(&Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::InZone(Zone::Battlefield),
        Filter::Colorless,
    ]),
});

pub static CARD: CardDef = Printed::ReaverDrone
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&if_then(
            Condition::Not(&exists(&ANOTHER_COLORLESS_CREATURE)),
            &lose_life(you(), 1),
        )),
    ])
    .wordings(&[Wording::of(0).says_you()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
