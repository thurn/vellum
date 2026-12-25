// Generated from the card store by `just card header`: notes go below the end marker.
//! The Doctor, EMH {3}{G/W}{G/W}
//! Legendary Artifact Creature — Illusion Doctor, 3/3
//!
//! When The Doctor enters, put a +1/+1 counter on target creature. Then put a +1/+1 counter on each
//! creature you control with a counter on it.
// End of the generated card header.
// Provisional (unread 880b0b0ec1a5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheDoctorEmh
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    with_any_counter(),
                ])),
                CounterKind::PlusOne,
                1,
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(1, Reference::It)])])
    .card();
