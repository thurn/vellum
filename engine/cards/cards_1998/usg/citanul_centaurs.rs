// Generated from the card store by `just card header`: notes go below the end marker.
//! Citanul Centaurs {3}{G}
//! Creature — Centaur, 6/3
//!
//! Shroud (This creature can't be the target of spells or abilities.)
//! Echo {3}{G} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Phase draft 6ae3cb28069a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CitanulCentaurs
    .keywords(Keywords::SHROUD)
    .abilities(&[Ability::echo(mana("{3}{G}"))])
    .card();
