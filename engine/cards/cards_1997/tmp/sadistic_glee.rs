// Generated from the card store by `just card header`: notes go below the end marker.
//! Sadistic Glee {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever a creature dies, put a +1/+1 counter on enchanted creature.
// End of the generated card header.
// Phase draft 0d649dd47f3a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SadisticGlee
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&add_counters(Objects::AttachedTo, CounterKind::PlusOne, 1)),
    ])
    .card();
