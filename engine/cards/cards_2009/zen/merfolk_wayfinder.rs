// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Wayfinder {2}{U}
//! Creature — Merfolk Scout, 1/2
//!
//! Flying
//! When this creature enters, reveal the top three cards of your library. Put all Island cards
//! revealed this way into your hand and the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerfolkWayfinder
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(3),
        take: Taken::ChooseRevealed(&Choose {
            count: u8::MAX,
            up_to: false,
            filter: Filter::Subtype(Subtype::Island),
            to: PutTo::Hand { reveal: false },
            different: None,
        }),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Bottom(LibraryOrder::Any),
    })])
    .card();
