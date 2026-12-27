// Generated from the card store by `just card header`: notes go below the end marker.
//! Ob Nixilis, Unshackled {4}{B}{B}
//! Legendary Creature — Demon, 4/4
//!
//! Flying, trample
//! Whenever an opponent searches their library, that player sacrifices a creature of their choice
//! and loses 10 life.
//! Whenever another creature dies, put a +1/+1 counter on Ob Nixilis.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObNixilisUnshackled
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::searches_library(each_opponent())).effect(&sequence(&[
            sacrifice_chosen(that_player(), creature(), 1),
            lose_life(that_player(), 10),
        ])),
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
