// Generated from the card store by `just card header`: notes go below the end marker.
//! Rockslide Elemental {2}{R}
//! Creature — Elemental, 1/1
//!
//! First strike
//! Whenever another creature dies, you may put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 724a50909115, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RockslideElemental
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1)))])
    .card();
