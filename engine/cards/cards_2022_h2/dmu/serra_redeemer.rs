// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra Redeemer {3}{W}{W}
//! Creature — Angel Soldier, 2/4
//!
//! Flying
//! Whenever another creature you control with power 2 or less enters, put two +1/+1 counters on
//! that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_most(2),
    ])),
);

pub static CARD: CardDef = Printed::SerraRedeemer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        that_card(),
        CounterKind::PlusOne,
        2,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
