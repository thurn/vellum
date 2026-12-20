// Generated from the card store by `just card header`: notes go below the end marker.
//! Disentomb {B}
//! Sorcery
//!
//! Return target creature card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 87ff2ce2898d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Disentomb
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
