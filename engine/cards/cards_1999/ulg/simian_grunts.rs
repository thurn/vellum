// Generated from the card store by `just card header`: notes go below the end marker.
//! Simian Grunts {2}{G}
//! Creature — Ape, 3/4
//!
//! Flash
//! Echo {2}{G} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Phase draft 762dd5418f32: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SimianGrunts
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::echo(mana("{2}{G}"))])
    .card();
