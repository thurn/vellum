// Generated from the card store by `just card header`: notes go below the end marker.
//! Workshop Assistant {3}
//! Artifact Creature — Construct, 1/2
//!
//! When this creature dies, return another target artifact card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 3fe0c7c76abb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WorkshopAssistant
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
