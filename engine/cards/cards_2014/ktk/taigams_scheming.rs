// Generated from the card store by `just card header`: notes go below the end marker.
//! Taigam's Scheming {1}{U}
//! Sorcery
//!
//! Surveil 5. (Look at the top five cards of your library, then put any number of them into your
//! graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (unread 43060a8e0a33, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TaigamsScheming
    .abilities(&[Ability::spell().effect(&surveil(you(), 5))])
    .card();
