// Generated from the card store by `just card header`: notes go below the end marker.
//! Elven Cache {2}{G}{G}
//! Sorcery
//!
//! Return target card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 10f5483d9e4d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvenCache
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&return_to_hand(target()))])
    .card();
