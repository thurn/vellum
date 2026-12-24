// Generated from the card store by `just card header`: notes go below the end marker.
//! Nourish {G}{G}
//! Instant
//!
//! You gain 6 life.
// End of the generated card header.
// Provisional (unread bb9b41bd2bf7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Nourish
    .abilities(&[Ability::spell().effect(&gain_life(you(), 6))])
    .card();
