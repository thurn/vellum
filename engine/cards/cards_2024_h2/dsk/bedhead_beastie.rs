// Generated from the card store by `just card header`: notes go below the end marker.
//! Bedhead Beastie {4}{R}{R}
//! Creature — Beast, 5/6
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Mountaincycling {2} ({2}, Discard this card: Search your library for a Mountain card, reveal it,
//! put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BedheadBeastie
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::typecycling(
        mana("{2}"),
        &typecycling_search(Filter::Subtype(Subtype::Mountain)),
    )])
    .card();
