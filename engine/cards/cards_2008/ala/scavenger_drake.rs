// Generated from the card store by `just card header`: notes go below the end marker.
//! Scavenger Drake {3}{B}
//! Creature — Drake, 1/1
//!
//! Flying
//! Whenever another creature dies, you may put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 03f8409c0fd9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScavengerDrake
    .keywords(Keywords::FLYING)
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
