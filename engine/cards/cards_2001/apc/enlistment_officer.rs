// Generated from the card store by `just card header`: notes go below the end marker.
//! Enlistment Officer {3}{W}
//! Creature — Human Soldier, 2/3
//!
//! First strike
//! When this creature enters, reveal the top four cards of your library. Put all Soldier cards
//! revealed this way into your hand and the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (unread 3e627181ed5a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnlistmentOfficer
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[when_enters(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(4),
        take: Taken::ChooseRevealed(&Choose {
            count: u8::MAX,
            up_to: false,
            filter: Filter::Subtype(Subtype::Soldier),
            to: PutTo::Hand { reveal: false },
            different: None,
        }),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Bottom(LibraryOrder::Any),
    })])
    .card();
