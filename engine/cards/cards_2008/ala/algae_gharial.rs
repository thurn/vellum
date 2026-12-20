// Generated from the card store by `just card header`: notes go below the end marker.
//! Algae Gharial {3}{G}
//! Creature — Crocodile, 1/1
//!
//! Shroud (This creature can't be the target of spells or abilities.)
//! Whenever another creature dies, you may put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 84cb4c6cad7f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlgaeGharial
    .keywords(Keywords::SHROUD)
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
