// Generated from the card store by `just card header`: notes go below the end marker.
//! Auroral Procession {G}{U}
//! Instant
//!
//! Return target card from your graveyard to your hand.
// End of the generated card header.
// Phase draft ec5138802dda: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuroralProcession
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&return_to_hand(target()))])
    .card();
