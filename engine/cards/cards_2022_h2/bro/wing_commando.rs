// Generated from the card store by `just card header`: notes go below the end marker.
//! Wing Commando {2}{U}
//! Creature — Human Soldier, 2/2
//!
//! Flying
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Phase draft 74c75dede0b5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingCommando
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::prowess()])
    .card();
