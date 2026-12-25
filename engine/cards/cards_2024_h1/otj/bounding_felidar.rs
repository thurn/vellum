// Generated from the card store by `just card header`: notes go below the end marker.
//! Bounding Felidar {5}{W}
//! Creature — Cat Beast Mount, 4/7
//!
//! Whenever this creature attacks while saddled, put a +1/+1 counter on each other creature you
//! control. You gain 1 life for each of those creatures.
//! Saddle 2 (Tap any number of other creatures you control with total power 2 or more: This Mount
//! becomes saddled until end of turn. Saddle only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OTHERS: Objects = Objects::Other(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::BoundingFelidar
    .abilities(&[
        Trigger::ATTACKS
            .while_(&Condition::Is(Objects::This, Filter::Saddled))
            .effect(&sequence(&[
                add_counters(OTHERS, CounterKind::PlusOne, 1),
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Count(&OTHERS),
                },
            ])),
        Ability::saddle(2),
    ])
    .card();
