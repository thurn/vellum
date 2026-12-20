// Generated from the card store by `just card header`: notes go below the end marker.
//! Burrog Befuddler {1}{U}
//! Creature — Frog Wizard, 2/1
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, target creature an opponent controls gets -1/-0 until end of turn.
// End of the generated card header.
// Phase draft 98f19865e058: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurrogBefuddler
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
            &[Modification::ModifyPt(-1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
