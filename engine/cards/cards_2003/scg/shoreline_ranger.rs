// Generated from the card store by `just card header`: notes go below the end marker.
//! Shoreline Ranger {5}{U}
//! Creature — Bird Soldier Ranger, 3/4
//!
//! Flying
//! Islandcycling {2} ({2}, Discard this card: Search your library for an Island card, reveal it,
//! put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 5e49aa8f6fc4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShorelineRanger
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::typecycling(
        mana("{2}"),
        &typecycling_search(Filter::Subtype(Subtype::Island)),
    )])
    .card();
