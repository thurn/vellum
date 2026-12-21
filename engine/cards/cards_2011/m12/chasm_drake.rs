// Generated from the card store by `just card header`: notes go below the end marker.
//! Chasm Drake {4}{U}
//! Creature — Drake, 3/3
//!
//! Flying
//! Whenever this creature attacks, target creature you control gains flying until end of turn.
// End of the generated card header.
// Phase draft 48fa82c60ffb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChasmDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
