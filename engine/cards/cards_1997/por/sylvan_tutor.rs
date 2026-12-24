// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvan Tutor {G}
//! Sorcery
//!
//! Search your library for a creature card, reveal it, then shuffle and put that card on top.
// End of the generated card header.
// Provisional (unread 8253a577633f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SylvanTutor
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::Types(Types::CREATURE),
        Found::RevealOnTopAfterShuffle,
    ))])
    .card();
