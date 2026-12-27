// Generated from the card store by `just card header`: notes go below the end marker.
//! Igneous Pouncer {4}{B}{R}
//! Creature — Elemental, 5/1
//!
//! Haste
//! Swampcycling {2}, mountaincycling {2} ({2}, Discard this card: Search your library for a Swamp
//! or Mountain card, reveal it, put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IgneousPouncer
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Swamp)),
        ),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Mountain)),
        ),
    ])
    .card();
