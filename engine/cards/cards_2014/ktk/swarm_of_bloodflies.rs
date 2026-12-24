// Generated from the card store by `just card header`: notes go below the end marker.
//! Swarm of Bloodflies {4}{B}
//! Creature — Insect, 0/0
//!
//! Flying
//! This creature enters with two +1/+1 counters on it.
//! Whenever another creature dies, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 6287aa202e0f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwarmOfBloodflies
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
