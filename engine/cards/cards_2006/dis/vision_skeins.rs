// Generated from the card store by `just card header`: notes go below the end marker.
//! Vision Skeins {1}{U}
//! Instant
//!
//! Each player draws two cards.
// End of the generated card header.
// Provisional (unread b8c0732dadd5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VisionSkeins
    .abilities(&[Ability::spell().effect(&draw(each_player(), 2))])
    .card();
