// Generated from the card store by `just card header`: notes go below the end marker.
//! Gurmag Rakshasa {4}{B}{B}
//! Creature — Demon, 5/5
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature enters, target creature an opponent controls gets -2/-2 until end of turn and
//! target creature you control gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GurmagRakshasa
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
            modify(
                nth_target(1),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
