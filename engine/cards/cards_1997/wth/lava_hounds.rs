// Generated from the card store by `just card header`: notes go below the end marker.
//! Lava Hounds {2}{R}{R}
//! Creature — Dog, 4/4
//!
//! Haste
//! When this creature enters, it deals 4 damage to you.
// End of the generated card header.
// Provisional (unread 480336b321c0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LavaHounds
    .keywords(Keywords::HASTE)
    .abilities(&[when_enters(&deal_damage_to(you(), 4))])
    .card();
