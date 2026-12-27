// Generated from the card store by `just card header`: notes go below the end marker.
//! Undergrowth Champion {1}{G}{G}
//! Creature — Elemental, 2/2
//!
//! If damage would be dealt to this creature while it has a +1/+1 counter on it, prevent that
//! damage and remove a +1/+1 counter from this creature.
//! Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::UndergrowthChampion
    .abilities(&[
        Ability::replacing(&Replacement::prevents_damage_remove_one_counter(
            CounterKind::PlusOne,
        )),
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
