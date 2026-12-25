// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeful Townsfolk {2}{W}
//! Creature — Human Citizen, 3/3
//!
//! Whenever one or more other creatures you control die, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 0ea2d45eb21c, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
)
.batched();

pub static CARD: CardDef = Printed::VengefulTownsfolk
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
