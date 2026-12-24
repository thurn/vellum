// Generated from the card store by `just card header`: notes go below the end marker.
//! Noble Templar {5}{W}
//! Creature — Human Cleric Soldier, 3/6
//!
//! Vigilance
//! Plainscycling {2} ({2}, Discard this card: Search your library for a Plains card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 0ffc6611e306, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NobleTemplar
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::typecycling(
        mana("{2}"),
        &typecycling_search(Filter::Subtype(Subtype::Plains)),
    )])
    .card();
