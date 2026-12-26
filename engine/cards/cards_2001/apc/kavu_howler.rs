// Generated from the card store by `just card header`: notes go below the end marker.
//! Kavu Howler {4}{G}{G}
//! Creature — Kavu, 4/5
//!
//! When this creature enters, reveal the top four cards of your library. Put all Kavu cards
//! revealed this way into your hand and the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (unread 58165dd68078, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KavuHowler
    .abilities(&[when_enters(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(4),
        take: Taken::ChooseRevealed(&Choose {
            count: u8::MAX,
            up_to: false,
            filter: Filter::Subtype(Subtype::Kavu),
            to: PutTo::Hand { reveal: false },
            different: None,
        }),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Bottom(LibraryOrder::Any),
    })])
    .card();
