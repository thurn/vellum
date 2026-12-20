// Generated from the card store by `just card header`: notes go below the end marker.
//! Rockslide Elemental {2}{R}
//! Creature — Elemental, 1/1
//!
//! First strike
//! Whenever another creature dies, you may put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 724a50909115: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
