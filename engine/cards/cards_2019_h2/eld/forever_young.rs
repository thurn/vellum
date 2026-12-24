// Generated from the card store by `just card header`: notes go below the end marker.
//! Forever Young {1}{B}
//! Sorcery
//!
//! Put any number of target creature cards from your graveyard on top of your library.
//! Draw a card.
// End of the generated card header.
// Phase draft 55b9ecbdb38c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForeverYoung
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            u8::MAX,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            put_into_library(target(), LibraryPosition::Top),
            draw(you(), 1),
        ]))])
    .card();
