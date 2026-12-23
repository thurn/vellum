// Generated from the card store by `just card header`: notes go below the end marker.
//! Shardless Outlander {7}
//! Artifact Creature — Construct Scout, 6/5
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal
//! it, put it into your hand, then shuffle.)
// End of the generated card header.
// Phase draft f0ba51b10fcd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShardlessOutlander
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::typecycling(
        mana("{2}"),
        &typecycling_search(Filter::All(&[
            Filter::Supertypes(Supertypes::BASIC),
            Filter::Types(Types::LAND),
        ])),
    )])
    .card();
