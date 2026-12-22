// Generated from the card store by `just card header`: notes go below the end marker.
//! Promised Kannushi {G}
//! Creature — Human Druid, 1/1
//!
//! Soulshift 7 (When this creature dies, you may return target Spirit card with mana value 7 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Phase draft ca58f187e0cb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PromisedKannushi
    .abilities(&[Ability::soulshift(7)])
    .card();
