// Generated from the card store by `just card header`: notes go below the end marker.
//! Flock Impostor {2}{W}
//! Creature — Shapeshifter, 2/2
//!
//! Changeling (This card is every creature type.)
//! Flash
//! Flying
//! When this creature enters, return up to one other target creature you control to its owner's
//! hand.
// End of the generated card header.
// Phase draft 110a8c0d4a0f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlockImpostor
    .keywords(
        Keywords::CHANGELING
            .union(Keywords::FLASH)
            .union(Keywords::FLYING),
    )
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&return_to_hand(target()))])
    .card();
