// Generated from the card store by `just card header`: notes go below the end marker.
//! Niblis of Dusk {2}{U}
//! Creature — Spirit, 2/1
//!
//! Flying
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Provisional (unread be8a82c5a30b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NiblisOfDusk
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::prowess()])
    .card();
