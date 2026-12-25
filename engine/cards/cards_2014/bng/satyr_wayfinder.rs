// Generated from the card store by `just card header`: notes go below the end marker.
//! Satyr Wayfinder {1}{G}
//! Creature — Satyr, 1/1
//!
//! When this creature enters, reveal the top four cards of your library. You may put a land card
//! from among them into your hand. Put the rest into your graveyard.
// End of the generated card header.
// Provisional (unread 938d226a2dcd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SatyrWayfinder
    .abilities(&[when_enters(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(4),
        take: Taken::ChooseRevealed(&Choose {
            count: 1,
            up_to: true,
            filter: Filter::Types(Types::LAND),
            to: PutTo::Hand { reveal: false },
            different: None,
        }),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Graveyard,
    })])
    .card();
