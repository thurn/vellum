// Generated from the card store by `just card header`: notes go below the end marker.
//! Matoya, Archon Elder {2}{U}
//! Legendary Creature — Human Warlock, 1/4
//!
//! Whenever you scry or surveil, draw a card. (Draw after you scry or surveil.)
// End of the generated card header.
// Provisional (unread 7b52e9aba835, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MatoyaArchonElder
    .abilities(&[
        Ability::triggered(&Trigger::scries_or_surveils(Players::You)).effect(&draw(you(), 1)),
    ])
    .card();
