// Generated from the card store by `just card header`: notes go below the end marker.
//! Malakir Cullblade {1}{B}
//! Creature — Vampire Warrior, 1/1
//!
//! Whenever a creature an opponent controls dies, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread bd78558d7fcd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::MalakirCullblade
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
