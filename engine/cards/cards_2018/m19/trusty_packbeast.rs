// Generated from the card store by `just card header`: notes go below the end marker.
//! Trusty Packbeast {2}{W}
//! Creature — Beast, 2/3
//!
//! When this creature enters, return target artifact card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 1ca6f144b416: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrustyPackbeast
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
