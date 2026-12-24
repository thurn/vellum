// Generated from the card store by `just card header`: notes go below the end marker.
//! Eclipsed Elf {B/G}{B/G}{B/G}
//! Creature — Elf Scout, 3/2
//!
//! When this creature enters, look at the top four cards of your library. You may reveal an Elf,
//! Swamp, or Forest card from among them and put it into your hand. Put the rest on the bottom of
//! your library in a random order.
// End of the generated card header.
// Provisional (unread 187765d4c212, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EclipsedElf
    .abilities(&[when_enters(&dig(
        you(),
        4,
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::Subtype(Subtype::Elf),
            Filter::Subtype(Subtype::Swamp),
            Filter::Subtype(Subtype::Forest),
        ]))),
        LibraryOrder::Random,
    ))])
    .card();
