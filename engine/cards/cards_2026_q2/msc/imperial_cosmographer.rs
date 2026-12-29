// Generated from the card store by `just card header`: notes go below the end marker.
//! Imperial Cosmographer {2}{U}
//! Creature — Kree Scientist, 2/3
//!
//! Vigilance
//! Whenever another creature you control leaves the battlefield without dying, put two +1/+1
//! counters on this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::ImperialCosmographer
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::LeavesWithoutDying,
        Subject::Another(creature_you_control()),
    ))
    .effect(&add_counters(this(), CounterKind::PlusOne, 2))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
