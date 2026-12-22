// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of the Palace Fields {5}{W}
//! Creature — Spirit, 3/2
//!
//! Flying, first strike
//! Soulshift 5 (When this creature dies, you may return target Spirit card with mana value 5 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Phase draft 01226e48aad4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamiOfThePalaceFields
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::FLYING))
    .abilities(&[Ability::soulshift(5)])
    .card();
