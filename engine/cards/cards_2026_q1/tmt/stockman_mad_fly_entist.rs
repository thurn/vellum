// Generated from the card store by `just card header`: notes go below the end marker.
//! Stockman, Mad Fly-entist {4}{U}
//! Legendary Creature — Insect Mutant Scientist, 3/4
//!
//! Flying
//! When Stockman enters, draw a card, then discard a card.
//! Islandcycling {2} ({2}, Discard this card: Search your library for an Island card, reveal it,
//! put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 35a34f113735, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StockmanMadFlyEntist
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Island)),
        ),
    ])
    .card();
