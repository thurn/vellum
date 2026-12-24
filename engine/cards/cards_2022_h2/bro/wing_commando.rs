// Generated from the card store by `just card header`: notes go below the end marker.
//! Wing Commando {2}{U}
//! Creature — Human Soldier, 2/2
//!
//! Flying
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Provisional (unread 74c75dede0b5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingCommando
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::prowess()])
    .card();
