// Generated from the card store by `just card header`: notes go below the end marker.
//! Slavering Branchsnapper {4}{G}{G}
//! Creature — Lizard, 7/6
//!
//! Trample
//! Forestcycling {2} ({2}, Discard this card: Search your library for a Forest card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlaveringBranchsnapper
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::typecycling(
        mana("{2}"),
        &typecycling_search(Filter::Subtype(Subtype::Forest)),
    )])
    .card();
