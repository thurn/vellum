// Generated from the card store by `just card header`: notes go below the end marker.
//! Vastwood Hydra {X}{G}{G}
//! Creature — Hydra, 0/0
//!
//! This creature enters with X +1/+1 counters on it.
//! When this creature dies, you may distribute a number of +1/+1 counters equal to the number of
//! +1/+1 counters on this creature among any number of creatures you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VastwoodHydra
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::triggered(&Trigger::DIES).effect(&may(
            you(),
            // The "you may" asks whether to choose any creature.
            &const {
                choosing_some(distribute_among_by(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    CounterKind::PlusOne,
                    Amount::Counters(Objects::This, CounterKind::PlusOne),
                ))
            },
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
