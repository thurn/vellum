// Generated from the card store by `just card header`: notes go below the end marker.
//! Decorated Champion {1}{G}
//! Creature — Elf Warrior, 2/2
//!
//! Whenever another Warrior your team controls enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const ANOTHER_WARRIOR: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Warrior),
        your_teams(),
    ])),
);

pub static CARD: CardDef = Printed::DecoratedChampion
    .abilities(&[Ability::triggered(&ANOTHER_WARRIOR).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
