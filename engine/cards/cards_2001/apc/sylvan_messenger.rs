// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvan Messenger {3}{G}
//! Creature — Elf, 2/2
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! When this creature enters, reveal the top four cards of your library. Put all Elf cards revealed
//! this way into your hand and the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SylvanMessenger
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(4),
        take: Taken::RevealAllMatching {
            filter: Filter::Subtype(Subtype::Elf),
            to: PutTo::Hand { reveal: false },
        },
        top: 0,
        top_optional: false,
        rest: LibraryRest::Bottom(LibraryOrder::Any),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
