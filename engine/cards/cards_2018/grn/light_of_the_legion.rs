// Generated from the card store by `just card header`: notes go below the end marker.
//! Light of the Legion {4}{W}{W}
//! Creature — Angel, 5/5
//!
//! Flying
//! Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with
//! lesser power.)
//! When this creature dies, put a +1/+1 counter on each white creature you control.
// End of the generated card header.
// Provisional (unread f5845380e8e2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightOfTheLegion
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::mentor(),
        Ability::triggered(&Trigger::DIES).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::WHITE),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
