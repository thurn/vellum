// Generated from the card store by `just card header`: notes go below the end marker.
//! Wings of the Guard {1}{W}
//! Creature — Bird, 1/1
//!
//! Flying
//! Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you
//! attacked this combat.)
// End of the generated card header.
// Provisional (unread b5ce28e907ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingsOfTheGuard
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::MELEE])
    .card();
