// Generated from the card store by `just card header`: notes go below the end marker.
//! Pestilent Syphoner {1}{B}
//! Creature — Phyrexian Insect, 1/1
//!
//! Flying
//! Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
// End of the generated card header.
// Phase draft 4a166332cb14: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PestilentSyphoner
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::toxic(1)])
    .card();
