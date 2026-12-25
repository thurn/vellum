// Generated from the card store by `just card header`: notes go below the end marker.
//! Perilous Research {1}{U}
//! Instant
//!
//! Draw two cards, then sacrifice a permanent.
// End of the generated card header.
// Provisional (unread b76696bfd457, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PerilousResearch
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        sacrifice_chosen(you(), Filter::Any, 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
