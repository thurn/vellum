// Generated from the card store by `just card header`: notes go below the end marker.
//! Hundred-Talon Kami {4}{W}
//! Creature — Spirit, 2/3
//!
//! Flying
//! Soulshift 4 (When this creature dies, you may return target Spirit card with mana value 4 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Phase draft 703a6554e5ed: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HundredTalonKami
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::soulshift(4)])
    .card();
