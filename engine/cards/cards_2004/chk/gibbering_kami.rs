// Generated from the card store by `just card header`: notes go below the end marker.
//! Gibbering Kami {3}{B}
//! Creature — Spirit, 2/2
//!
//! Flying
//! Soulshift 3 (When this creature dies, you may return target Spirit card with mana value 3 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Phase draft 2fb25a952dc6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GibberingKami
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::soulshift(3)])
    .card();
