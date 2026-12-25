// Generated from the card store by `just card header`: notes go below the end marker.
//! Loyal Guardian {4}{G}
//! Creature — Rhino, 4/4
//!
//! Trample
//! Lieutenant — At the beginning of combat on your turn, if you control your commander, put a +1/+1
//! counter on each creature you control.
// End of the generated card header.
// Provisional (unread f371547e3360, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoyalGuardian
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Commander,
                        Filter::Owned(&Players::You),
                        Filter::Whose(&Players::You),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .lieutenant()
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
