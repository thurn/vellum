// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeskai Barricade {1}{W}
//! Creature — Wall, 0/4
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Defender
//! When this creature enters, you may return another target creature you control to its owner's
//! hand.
// End of the generated card header.
// Phase draft 6542edcafb84: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeskaiBarricade
    .keywords(Keywords::DEFENDER.union(Keywords::FLASH))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
