// Generated from the card store by `just card header`: notes go below the end marker.
//! Ouroboroid {2}{G}{G}
//! Creature — Plant Wurm, 1/3
//!
//! At the beginning of combat on your turn, put X +1/+1 counters on each creature you control,
//! where X is this creature's power.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ouroboroid
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &Effect::AddCounters {
                objects: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                kind: CounterKind::PlusOne,
                count: Amount::Power(Objects::This),
            },
        ),
    ])
    .card();
