// Generated from the card store by `just card header`: notes go below the end marker.
//! Worldly Tutor {G}
//! Instant
//!
//! Search your library for a creature card, reveal it, then shuffle and put the card on top.
// End of the generated card header.
// Provisional (unread 3f6fceeeef13, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WorldlyTutor
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::Types(Types::CREATURE),
        Found::RevealOnTopAfterShuffle,
    ))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(0, Reference::It), (1, Reference::The(ReferenceNoun::Card))])])
    .card();
