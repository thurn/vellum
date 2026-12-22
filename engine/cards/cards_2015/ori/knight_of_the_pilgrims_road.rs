// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of the Pilgrim's Road {2}{W}
//! Creature — Human Knight, 3/2
//!
//! Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1
//! counter on it and it becomes renowned.)
// End of the generated card header.
// Phase draft 6ce916e15b10: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfThePilgrimsRoad
    .abilities(&[Ability::renown(1)])
    .card();
