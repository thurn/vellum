// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Bot {2}
//! Artifact Creature — Spider Robot Scout, 2/1
//!
//! Reach
//! When this creature enters, you may search your library for a basic land card, reveal it, then
//! shuffle and put that card on top.
// End of the generated card header.
// Phase draft 9d5c6753d7ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiderBot
    .keywords(Keywords::REACH)
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealOnTopAfterShuffle,
        ),
    ))])
    .card();
