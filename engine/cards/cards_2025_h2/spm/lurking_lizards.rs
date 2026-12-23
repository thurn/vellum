// Generated from the card store by `just card header`: notes go below the end marker.
//! Lurking Lizards {1}{G}
//! Creature — Lizard Villain, 1/3
//!
//! Trample
//! Whenever you cast a spell with mana value 4 or greater, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LurkingLizards
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, mana_value_at_least(4)))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
