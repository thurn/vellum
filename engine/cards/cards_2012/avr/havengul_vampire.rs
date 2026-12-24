// Generated from the card store by `just card header`: notes go below the end marker.
//! Havengul Vampire {3}{R}
//! Creature — Vampire, 2/2
//!
//! Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
//! Whenever another creature dies, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 22a30a873e5a, rulings, ui): `just set debt` says what is left to settle.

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
