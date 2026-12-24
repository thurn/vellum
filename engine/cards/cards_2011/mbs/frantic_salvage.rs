// Generated from the card store by `just card header`: notes go below the end marker.
//! Frantic Salvage {3}{W}
//! Instant
//!
//! Put any number of target artifact cards from your graveyard on top of your library.
//! Draw a card.
// End of the generated card header.
// Phase draft cef1d5710fa0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FranticSalvage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            u8::MAX,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            put_into_library(target(), LibraryPosition::Top),
            draw(you(), 1),
        ]))])
    .card();
