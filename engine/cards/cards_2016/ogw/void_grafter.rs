// Generated from the card store by `just card header`: notes go below the end marker.
//! Void Grafter {1}{G}{U}
//! Creature — Eldrazi Drone, 2/4
//!
//! Devoid (This card has no color.)
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, another target creature you control gains hexproof until end of turn.
// End of the generated card header.
// Phase draft 5b63c3e66346: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoidGrafter
    .keywords(Keywords::DEVOID.union(Keywords::FLASH))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HEXPROOF)],
            Duration::EndOfTurn,
        ))])
    .card();
