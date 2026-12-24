// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeskai Windscout {2}{U}
//! Creature — Bird Scout, 2/1
//!
//! Flying
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Provisional (unread 0d3e440858de, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeskaiWindscout
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::prowess()])
    .card();
