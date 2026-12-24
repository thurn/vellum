// Generated from the card store by `just card header`: notes go below the end marker.
//! Phalanx Leader {W}{W}
//! Creature — Human Soldier, 1/1
//!
//! Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on each
//! creature you control.
// End of the generated card header.
// Provisional (unread 0063366249ab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhalanxLeader
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                1,
            )),
    ])
    .card();
