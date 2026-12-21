// Generated from the card store by `just card header`: notes go below the end marker.
//! Salvage {G}
//! Sorcery
//!
//! Put target card from your graveyard on top of your library.
// End of the generated card header.
// Phase draft b708451dcf2b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Salvage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
