// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Ringleader {3}{R}
//! Creature — Goblin, 2/2
//!
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! When this creature enters, reveal the top four cards of your library. Put all Goblin cards
//! revealed this way into your hand and the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinRingleader
    .keywords(Keywords::HASTE)
    .abilities(&[when_enters(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(4),
        take: Taken::ChooseRevealed(&Choose {
            count: u8::MAX,
            up_to: false,
            filter: Filter::Subtype(Subtype::Goblin),
            to: PutTo::Hand { reveal: false },
            different: None,
        }),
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
