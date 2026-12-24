// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunscorch Regent {3}{W}{W}
//! Creature — Dragon, 4/3
//!
//! Flying
//! Whenever an opponent casts a spell, put a +1/+1 counter on this creature and you gain 1 life.
// End of the generated card header.
// Provisional (unread 0a2f77c6ff57, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunscorchRegent
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any)).effect(&sequence(
            &[
                add_counters(this(), CounterKind::PlusOne, 1),
                gain_life(you(), 1),
            ],
        )),
    ])
    .card();
