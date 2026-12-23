// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Mechanist {3}{U}
//! Artifact Creature — Faerie Artificer, 2/2
//!
//! Flying
//! When this creature enters, look at the top three cards of your library. You may reveal an
//! artifact card from among them and put it into your hand. Put the rest on the bottom of your
//! library in any order.
// End of the generated card header.
// Phase draft de066bb16cb3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaerieMechanist
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&dig(
        you(),
        3,
        Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::ARTIFACT))),
        LibraryOrder::Any,
    ))])
    .card();
