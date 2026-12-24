// Generated from the card store by `just card header`: notes go below the end marker.
//! Citywatch Sphinx {5}{U}
//! Creature — Sphinx, 5/4
//!
//! Flying
//! When this creature dies, surveil 2. (Look at the top two cards of your library, then put any
//! number of them into your graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (unread 0e32a5da6c07, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CitywatchSphinx
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&surveil(you(), 2))])
    .card();
