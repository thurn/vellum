// Generated from the card store by `just card header`: notes go below the end marker.
//! Idyllic Tutor {2}{W}
//! Sorcery
//!
//! Search your library for an enchantment card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread b51057ce27da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IdyllicTutor
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::Types(Types::ENCHANTMENT),
        Found::RevealToHand,
    ))])
    .card();
