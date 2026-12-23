// Generated from the card store by `just card header`: notes go below the end marker.
//! Plumecreed Mentor {1}{W}{U}
//! Creature — Bird Scout, 2/3
//!
//! Flying
//! Whenever this creature or another creature you control with flying enters, put a +1/+1 counter
//! on target creature you control without flying.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::PlumecreedMentor
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        Subject::ThisOr(Filter::All(&[
            creature(),
            yours(),
            Filter::Keywords(Keywords::FLYING),
        ])),
    ))
    .target(&TargetSpec::permanent(Filter::All(&[
        creature(),
        yours(),
        Filter::Not(&Filter::Keywords(Keywords::FLYING)),
    ])))
    .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
