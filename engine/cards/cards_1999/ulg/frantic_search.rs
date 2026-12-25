// Generated from the card store by `just card header`: notes go below the end marker.
//! Frantic Search {2}{U}
//! Instant
//!
//! Draw two cards, then discard two cards. Untap up to three lands.
// End of the generated card header.
// Provisional (unread 1923452c5ee7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FranticSearch
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        discard(you(), 2),
        untap_up_to(you(), 3, permanents(Filter::Types(Types::LAND))),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop])])
    .card();
