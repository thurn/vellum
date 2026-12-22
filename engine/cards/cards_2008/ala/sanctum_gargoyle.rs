// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctum Gargoyle {3}{W}
//! Artifact Creature — Gargoyle, 2/3
//!
//! Flying
//! When this creature enters, you may return target artifact card from your graveyard to your hand.
// End of the generated card header.
// Phase draft b53fe7dfb044: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanctumGargoyle
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
