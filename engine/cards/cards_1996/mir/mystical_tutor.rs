// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystical Tutor {U}
//! Instant
//!
//! Search your library for an instant or sorcery card, reveal it, then shuffle and put that card on
//! top.
// End of the generated card header.
// Provisional (unread b0fd2638dade, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticalTutor
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
        Found::RevealOnTopAfterShuffle,
    ))])
    .card();
