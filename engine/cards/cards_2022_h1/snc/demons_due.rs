// Generated from the card store by `just card header`: notes go below the end marker.
//! Demon's Due {3}{B}
//! Instant
//!
//! Scry 2, then draw two cards. You lose 2 life.
// End of the generated card header.
// Provisional (unread a5e2e9470b8b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonsDue
    .abilities(&[Ability::spell().effect(&sequence(&[
        scry(you(), 2),
        draw(you(), 2),
        lose_life(you(), 2),
    ]))])
    .card();
