// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigiled Starfish {1}{U}
//! Creature — Starfish, 0/3
//!
//! {T}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 0b241f024da4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SigiledStarfish
    .abilities(&[Ability::activated(Cost::TAP).effect(&scry(you(), 1))])
    .card();
