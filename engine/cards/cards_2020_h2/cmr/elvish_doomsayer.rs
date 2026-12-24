// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Doomsayer {1}{B}
//! Creature — Elf Shaman, 1/1
//!
//! When this creature dies, each opponent discards a card.
// End of the generated card header.
// Provisional (unread e51486a54ce4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishDoomsayer
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&discard(each_opponent(), 1))])
    .card();
