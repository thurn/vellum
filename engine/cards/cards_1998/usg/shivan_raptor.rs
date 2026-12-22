// Generated from the card store by `just card header`: notes go below the end marker.
//! Shivan Raptor {2}{R}
//! Creature — Dinosaur, 3/1
//!
//! First strike, haste
//! Echo {2}{R} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Phase draft 8460b5675269: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShivanRaptor
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::HASTE))
    .abilities(&[Ability::echo(mana("{2}{R}"))])
    .card();
