// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of Wundagore {1}{G}
//! Creature — Cat Knight Villain, 2/1
//!
//! Trample
//! Whenever you put a +1/+1 counter on another creature, put a +1/+1 counter on this creature. This
//! ability triggers only once each turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfWundagore
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::counters_put(
                Some(CounterKind::PlusOne),
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
            .whose(Players::You)
        },
    )
    .triggers_once_each_turn()
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
