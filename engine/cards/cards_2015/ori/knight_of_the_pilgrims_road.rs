// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of the Pilgrim's Road {2}{W}
//! Creature — Human Knight, 3/2
//!
//! Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1
//! counter on it and it becomes renowned.)
// End of the generated card header.
// Provisional (unread 6ce916e15b10, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfThePilgrimsRoad
    .abilities(&[Ability::renown(1)])
    .card();
