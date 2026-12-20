// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambush Gigapede {4}{B}{B}
//! Creature — Insect, 6/2
//!
//! Flash
//! When this creature enters, target creature an opponent controls gets -2/-2 until end of turn.
// End of the generated card header.
// Phase draft b8b0e4129cc9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmbushGigapede
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ))])
    .card();
