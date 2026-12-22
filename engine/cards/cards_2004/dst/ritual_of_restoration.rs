// Generated from the card store by `just card header`: notes go below the end marker.
//! Ritual of Restoration {W}
//! Sorcery
//!
//! Return target artifact card from your graveyard to your hand.
// End of the generated card header.
// Phase draft a2759ea56d10: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RitualOfRestoration
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
