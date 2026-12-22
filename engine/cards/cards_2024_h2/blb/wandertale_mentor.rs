// Generated from the card store by `just card header`: notes go below the end marker.
//! Wandertale Mentor {R}{G}
//! Creature — Raccoon Bard, 2/2
//!
//! Whenever you expend 4, put a +1/+1 counter on this creature. (You expend 4 as you spend your
//! fourth total mana to cast spells during a turn.)
//! {T}: Add {R} or {G}.
// End of the generated card header.
// Phase draft ff3ec81a8d09: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WandertaleMentor
    .abilities(&[
        Ability::triggered(&Trigger::expends(Players::You, 4)).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
    ])
    .card();
