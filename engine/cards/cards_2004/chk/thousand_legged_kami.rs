// Generated from the card store by `just card header`: notes go below the end marker.
//! Thousand-legged Kami {6}{G}{G}
//! Creature — Spirit, 6/6
//!
//! Soulshift 7 (When this creature dies, you may return target Spirit card with mana value 7 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Phase draft c5fc8ebc24e4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThousandLeggedKami
    .abilities(&[Ability::soulshift(7)])
    .card();
