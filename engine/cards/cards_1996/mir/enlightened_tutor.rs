// Generated from the card store by `just card header`: notes go below the end marker.
//! Enlightened Tutor {W}
//! Instant
//!
//! Search your library for an artifact or enchantment card, reveal it, then shuffle and put that
//! card on top.
// End of the generated card header.
// Provisional (unread 4605fc7d6dd7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnlightenedTutor
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::ENCHANTMENT),
        ]),
        Found::RevealOnTopAfterShuffle,
    ))])
    .card();
