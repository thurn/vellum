// Generated from the card store by `just card header`: notes go below the end marker.
//! Glint-Nest Crane {1}{U}
//! Creature — Bird, 1/3
//!
//! Flying
//! When this creature enters, look at the top four cards of your library. You may reveal an
//! artifact card from among them and put it into your hand. Put the rest on the bottom of your
//! library in any order.
// End of the generated card header.
// Provisional (unread 06460143c039, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlintNestCrane
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&dig(
        you(),
        4,
        Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::ARTIFACT))),
        LibraryOrder::Any,
    ))])
    .card();
