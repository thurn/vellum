// Generated from the card store by `just card header`: notes go below the end marker.
//! Floriferous Vinewall {1}{G}
//! Creature — Plant Wall, 0/2
//!
//! Defender
//! When this creature enters, look at the top six cards of your library. You may reveal a land card
//! from among them and put it into your hand. Put the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Phase draft 10894942051c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FloriferousVinewall
    .keywords(Keywords::DEFENDER)
    .abilities(&[when_enters(&dig(
        you(),
        6,
        Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::LAND))),
        LibraryOrder::Random,
    ))])
    .card();
