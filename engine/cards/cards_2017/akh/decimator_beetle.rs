// Generated from the card store by `just card header`: notes go below the end marker.
//! Decimator Beetle {3}{B}{G}
//! Creature — Insect, 4/5
//!
//! When this creature enters, put a -1/-1 counter on target creature you control.
//! Whenever this creature attacks, remove a -1/-1 counter from target creature you control and put
//! a -1/-1 counter on up to one target creature defending player controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURE: TargetSpec = TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::DecimatorBeetle
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&YOUR_CREATURE)
            .effect(&add_counters(target(), CounterKind::MinusOne, 1)),
        Ability::triggered(&Trigger::ATTACKS)
            .targeting(&[
                YOUR_CREATURE,
                TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::DefendingPlayer),
                    ]),
                ),
            ])
            .effect(&sequence(&[
                remove_counters(target(), CounterKind::MinusOne, 1),
                add_counters(nth_target(1), CounterKind::MinusOne, 1),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
