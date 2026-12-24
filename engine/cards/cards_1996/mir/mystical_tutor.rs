// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystical Tutor {U}
//! Instant
//!
//! Search your library for an instant or sorcery card, reveal it, then shuffle and put that card on
//! top.
// End of the generated card header.
// Phase draft b0fd2638dade: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticalTutor
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
        Found::RevealOnTopAfterShuffle,
    ))])
    .card();
