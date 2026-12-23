// Generated from the card store by `just card header`: notes go below the end marker.
//! Topiary Panther {4}{G}{G}
//! Creature — Plant Cat, 6/5
//!
//! Trample
//! Basic landcycling {1}{G} ({1}{G}, Discard this card: Search your library for a basic land card,
//! reveal it, put it into your hand, then shuffle.)
// End of the generated card header.
// Phase draft 38b7bb74371f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TopiaryPanther
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::typecycling(
        mana("{1}{G}"),
        &typecycling_search(Filter::All(&[
            Filter::Supertypes(Supertypes::BASIC),
            Filter::Types(Types::LAND),
        ])),
    )])
    .card();
