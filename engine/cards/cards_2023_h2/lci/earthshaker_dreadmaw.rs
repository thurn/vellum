// Generated from the card store by `just card header`: notes go below the end marker.
//! Earthshaker Dreadmaw {4}{G}{G}
//! Creature — Dinosaur, 6/6
//!
//! Trample
//! When this creature enters, draw a card for each other Dinosaur you control.
// End of the generated card header.
// Phase draft 21690fe76e20: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarthshakerDreadmaw
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&Effect::Draw {
        player: you(),
        count: Amount::Count(&Objects::Other(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Dinosaur),
            Filter::Whose(&Players::You),
        ])))),
    })])
    .card();
