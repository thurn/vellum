// Generated from the card store by `just card header`: notes go below the end marker.
//! Junk Diver {3}
//! Artifact Creature — Bird, 1/1
//!
//! Flying
//! When this creature dies, return another target artifact card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 0a9ea934d109: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JunkDiver
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(
            &TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&return_to_hand(target()))])
    .card();
