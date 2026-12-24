// Generated from the card store by `just card header`: notes go below the end marker.
//! Riverwheel Aerialists {5}{U}
//! Creature — Djinn Monk, 4/5
//!
//! Flying
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Provisional (unread 8415912e5975, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverwheelAerialists
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::prowess()])
    .card();
