// Generated from the card store by `just card header`: notes go below the end marker.
//! Bilious Skulldweller {B}
//! Creature — Phyrexian Insect, 1/1
//!
//! Deathtouch
//! Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
// End of the generated card header.
// Phase draft e635eccce666: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BiliousSkulldweller
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::toxic(1)])
    .card();
