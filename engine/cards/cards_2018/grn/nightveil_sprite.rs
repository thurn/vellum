// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightveil Sprite {1}{U}
//! Creature — Faerie Rogue, 1/2
//!
//! Flying
//! Whenever this creature attacks, surveil 1. (Look at the top card of your library. You may put it
//! into your graveyard.)
// End of the generated card header.
// Provisional (unread 276b40239afe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightveilSprite
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&surveil(you(), 1))])
    .card();
