// Generated from the card store by `just card header`: notes go below the end marker.
//! Succumb to Temptation {1}{B}{B}
//! Instant
//!
//! You draw two cards and you lose 2 life.
// End of the generated card header.
// Provisional (unread a44a7417c3d3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuccumbToTemptation
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 2), lose_life(you(), 2)]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
