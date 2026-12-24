// Generated from the card store by `just card header`: notes go below the end marker.
//! Timberland Ancient {4}{G}{G}
//! Creature — Treefolk, 6/5
//!
//! Reach, trample
//! Forestcycling {2} ({2}, Discard this card: Search your library for a Forest card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 4f6a97285b5c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimberlandAncient
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[Ability::typecycling(
        mana("{2}"),
        &typecycling_search(Filter::Subtype(Subtype::Forest)),
    )])
    .card();
