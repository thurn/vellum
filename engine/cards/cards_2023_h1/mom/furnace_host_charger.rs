// Generated from the card store by `just card header`: notes go below the end marker.
//! Furnace Host Charger {5}{R}
//! Creature — Phyrexian Giant, 5/5
//!
//! Haste
//! Mountaincycling {2} ({2}, Discard this card: Search your library for a Mountain card, reveal it,
//! put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 1abb78e84e1f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FurnaceHostCharger
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::typecycling(
        mana("{2}"),
        &typecycling_search(Filter::Subtype(Subtype::Mountain)),
    )])
    .card();
