// Generated from the card store by `just card header`: notes go below the end marker.
//! Eclipsed Boggart {B/R}{B/R}{B/R}
//! Creature — Goblin Scout, 2/3
//!
//! When this creature enters, look at the top four cards of your library. You may reveal a Goblin,
//! Swamp, or Mountain card from among them and put it into your hand. Put the rest on the bottom of
//! your library in a random order.
// End of the generated card header.
// Provisional (unread c73b41225d93, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EclipsedBoggart
    .abilities(&[when_enters(&dig(
        you(),
        4,
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::Subtype(Subtype::Goblin),
            Filter::Subtype(Subtype::Swamp),
            Filter::Subtype(Subtype::Mountain),
        ]))),
        LibraryOrder::Random,
    ))])
    .card();
