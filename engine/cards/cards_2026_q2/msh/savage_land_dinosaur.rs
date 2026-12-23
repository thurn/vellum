// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Land Dinosaur {4}{G}{G}
//! Creature — Dinosaur, 7/6
//!
//! Trample
//! Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal
//! it, put it into your hand, then shuffle.)
// End of the generated card header.
// Phase draft 7b76eb49f4ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavageLandDinosaur
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::typecycling(
        mana("{2}"),
        &typecycling_search(Filter::All(&[
            Filter::Supertypes(Supertypes::BASIC),
            Filter::Types(Types::LAND),
        ])),
    )])
    .card();
