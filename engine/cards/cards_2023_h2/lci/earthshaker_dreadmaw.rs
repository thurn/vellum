// Generated from the card store by `just card header`: notes go below the end marker.
//! Earthshaker Dreadmaw {4}{G}{G}
//! Creature — Dinosaur, 6/6
//!
//! Trample
//! When this creature enters, draw a card for each other Dinosaur you control.
// End of the generated card header.
// Provisional (unread 21690fe76e20, rulings, ui): `just set debt` says what is left to settle.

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
