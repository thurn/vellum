// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonrise Cleric {1}{W/B}{W/B}
//! Creature — Bat Cleric, 2/3
//!
//! Flying
//! Whenever this creature attacks, you gain 1 life.
// End of the generated card header.
// Provisional (unread 9db672842776, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonriseCleric
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&gain_life(you(), 1))])
    .card();
