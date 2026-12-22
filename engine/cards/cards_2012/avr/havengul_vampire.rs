// Generated from the card store by `just card header`: notes go below the end marker.
//! Havengul Vampire {3}{R}
//! Creature — Vampire, 2/2
//!
//! Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
//! Whenever another creature dies, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 22a30a873e5a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HavengulVampire
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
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
