// Generated from the card store by `just card header`: notes go below the end marker.
//! Sengir Bats {1}{B}{B}
//! Creature — Bat, 1/2
//!
//! Flying
//! Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (unread 3e222bbcc5ea, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DealtDamageByThisThisTurn,
    ])),
);

pub static CARD: CardDef = Printed::SengirBats
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
