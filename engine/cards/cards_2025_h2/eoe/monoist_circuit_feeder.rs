// Generated from the card store by `just card header`: notes go below the end marker.
//! Monoist Circuit-Feeder {4}{B}{B}
//! Artifact Creature — Nautilus, 4/4
//!
//! Flying
//! When this creature enters, until end of turn, target creature you control gets +X/+0 and target
//! creature an opponent controls gets -0/-X, where X is the number of artifacts you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of artifacts you control."
const ARTIFACTS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    yours(),
])));

pub static CARD: CardDef = Printed::MonoistCircuitFeeder
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::plus_pt_by(&ARTIFACTS, &Amount::Fixed(0))],
                Duration::EndOfTurn,
            ),
            modify(
                nth_target(1),
                &[Modification::minus_pt_by(&Amount::Fixed(0), &ARTIFACTS)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
