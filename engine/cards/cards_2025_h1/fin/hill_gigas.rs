// Generated from the card store by `just card header`: notes go below the end marker.
//! Hill Gigas {4}{R}{R}
//! Creature — Giant, 5/4
//!
//! Trample, haste
//! Mountaincycling {2} ({2}, Discard this card: Search your library for a Mountain card, reveal it,
//! put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HillGigas
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[Ability::typecycling(
        mana("{2}"),
        &typecycling_search(Filter::Subtype(Subtype::Mountain)),
    )])
    .card();
