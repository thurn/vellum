// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of Lunacy {4}{B}{B}
//! Creature — Spirit, 4/1
//!
//! Flying
//! Soulshift 5 (When this creature dies, you may return target Spirit card with mana value 5 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Phase draft ef86f11919a1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamiOfLunacy
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::soulshift(5)])
    .card();
