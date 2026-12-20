// Generated from the card store by `just card header`: notes go below the end marker.
//! Regrowth {1}{G}
//! Sorcery
//!
//! Return target card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 4db781d8c4ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Regrowth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&return_to_hand(target()))])
    .card();
