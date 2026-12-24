// Generated from the card store by `just card header`: notes go below the end marker.
//! Il Mheg Pixie {1}{U}
//! Creature — Faerie, 2/1
//!
//! Flying
//! Whenever this creature attacks, surveil 1. (Look at the top card of your library. You may put it
//! into your graveyard.)
// End of the generated card header.
// Provisional (unread 4dadfcc574f5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IlMhegPixie
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&surveil(you(), 1))])
    .card();
