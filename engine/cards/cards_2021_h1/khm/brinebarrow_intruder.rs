// Generated from the card store by `just card header`: notes go below the end marker.
//! Brinebarrow Intruder {U}
//! Creature — Human Rogue, 1/2
//!
//! Flash
//! When this creature enters, target creature an opponent controls gets -2/-0 until end of turn.
// End of the generated card header.
// Phase draft ed92f2b02e6a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrinebarrowIntruder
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
            &[Modification::ModifyPt(-2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
