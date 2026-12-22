// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Mesmerist {1}{U}
//! Creature — Vedalken Wizard, 2/1
//!
//! Whenever this creature attacks, target creature an opponent controls gets -2/-0 until end of
//! turn.
// End of the generated card header.
// Phase draft 959973629daa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VedalkenMesmerist
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
