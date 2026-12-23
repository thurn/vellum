// Generated from the card store by `just card header`: notes go below the end marker.
//! Stalwart Successor {1}{B}{G}
//! Creature — Human Warrior, 3/2
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever one or more counters are put on a creature you control, if it's the first time counters
//! have been put on that creature this turn, put a +1/+1 counter on that creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StalwartSuccessor
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::counters_put(
                None,
                vellum_card::Subject::A(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
            )
            .batched()
        },
    )
    .only_if(&Condition::FirstCountersThisTurn(Objects::TriggeredOn))
    .effect(&add_counters(
        Objects::TriggeredOn,
        CounterKind::PlusOne,
        1,
    ))])
    .card();
