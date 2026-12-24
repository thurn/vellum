// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightshell Duo {3}{U}
//! Creature — Rat Otter, 3/4
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! When this creature enters, surveil 2. (Look at the top two cards of your library, then put any
//! number of them into your graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (unread 4a37c4ecc4a6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightshellDuo
    .abilities(&[Ability::prowess(), when_enters(&surveil(you(), 2))])
    .card();
