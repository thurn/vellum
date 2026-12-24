// Generated from the card store by `just card header`: notes go below the end marker.
//! Lotus Path Djinn {3}{U}
//! Creature — Djinn Monk, 2/3
//!
//! Flying
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Provisional (unread 4e57b355f590, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LotusPathDjinn
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::prowess()])
    .card();
