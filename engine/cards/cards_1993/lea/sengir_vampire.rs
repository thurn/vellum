// Generated from the card store by `just card header`: notes go below the end marker.
//! Sengir Vampire {3}{B}{B}
//! Creature — Vampire, 4/4
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (unread ddbd9581853d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DealtDamageByThisThisTurn,
    ])),
);

pub static CARD: CardDef = Printed::SengirVampire
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
