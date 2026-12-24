// Generated from the card store by `just card header`: notes go below the end marker.
//! Lórien Revealed {3}{U}{U}
//! Sorcery
//!
//! Draw three cards.
//! Islandcycling {1} ({1}, Discard this card: Search your library for an Island card, reveal it,
//! put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread bfcfe8e5f3ea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LorienRevealed
    .abilities(&[
        Ability::spell().effect(&draw(you(), 3)),
        Ability::typecycling(
            mana("{1}"),
            &typecycling_search(Filter::Subtype(Subtype::Island)),
        ),
    ])
    .card();
