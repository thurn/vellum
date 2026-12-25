// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Rejuvenator {2}{G}
//! Creature — Elf Druid, 1/1
//!
//! When this creature enters, look at the top five cards of your library. You may put a land card
//! from among them onto the battlefield tapped. Put the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Provisional (unread 1c8292d384cc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishRejuvenator
    .abilities(&[when_enters(&dig_choose(
        you(),
        5,
        &Choose {
            count: 1,
            up_to: true,
            filter: Filter::Types(Types::LAND),
            to: PutTo::Battlefield { tapped: true },
            different: None,
        },
        LibraryRest::Bottom(LibraryOrder::Random),
    ))])
    .card();
