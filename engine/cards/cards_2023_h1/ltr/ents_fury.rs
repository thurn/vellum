// Generated from the card store by `just card header`: notes go below the end marker.
//! Ent's Fury {1}{G}
//! Sorcery
//!
//! Put a +1/+1 counter on target creature you control if its power is 4 or greater. Then that
//! creature gets +1/+1 until end of turn and fights target creature you don't control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EntsFury
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Whose(&Players::You)),
            ])),
        ])
        .effect(&sequence(&[
            if_then(
                Condition::Compare(
                    Amount::Power(nth_target(0)),
                    Comparison::AtLeast,
                    Amount::Fixed(4),
                ),
                &add_counters(target(), CounterKind::PlusOne, 1),
            ),
            modify(
                nth_target(0),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
            fight(nth_target(0), nth_target(1)),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen, Join::And])])
    .card();
