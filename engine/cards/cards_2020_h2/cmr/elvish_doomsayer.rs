// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Doomsayer {1}{B}
//! Creature — Elf Shaman, 1/1
//!
//! When this creature dies, each opponent discards a card.
// End of the generated card header.
// Phase draft e51486a54ce4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishDoomsayer
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&discard(each_opponent(), 1))])
    .card();
