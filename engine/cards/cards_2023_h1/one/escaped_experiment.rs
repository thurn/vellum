// Generated from the card store by `just card header`: notes go below the end marker.
//! Escaped Experiment {1}{U}
//! Artifact Creature — Phyrexian Beast, 2/1
//!
//! Whenever this creature attacks, target creature an opponent controls gets -X/-0 until end of
//! turn, where X is the number of artifacts you control.
// End of the generated card header.
// Provisional (unread b8679abc5a05, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EscapedExperiment
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Fixed(0),
                PtSigns::MinusPlus,
            )],
            Duration::EndOfTurn,
        ))])
    .card();
