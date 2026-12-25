// Generated from the card store by `just card header`: notes go below the end marker.
//! Seedpod Caretaker {2}{W}
//! Creature — Phyrexian Cleric, 2/2
//!
//! When this creature enters, choose one —
//! • Put a +1/+1 counter on target artifact or creature you control.
//! • Transform target Incubator token you control.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeedpodCaretaker
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &add_counters(target(), CounterKind::PlusOne, 1),
                &[TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                    Filter::Whose(&Players::You),
                ]))],
            ),
            Mode::new(
                &transform(target()),
                &[TargetSpec::permanent(Filter::All(&[
                    Filter::Token,
                    Filter::Subtype(Subtype::Incubator),
                    Filter::Whose(&Players::You),
                ]))],
            ),
        ])),
    ])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
