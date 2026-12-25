// Generated from the card store by `just card header`: notes go below the end marker.
//! Glorifier of Suffering {2}{W}
//! Creature — Vampire Soldier, 3/2
//!
//! When this creature enters, you may sacrifice another creature or artifact. When you do, put a
//! +1/+1 counter on each of up to two target creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlorifierOfSuffering
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &sacrifice_another(
                    you(),
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::ARTIFACT),
                    ]),
                ),
            ),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
