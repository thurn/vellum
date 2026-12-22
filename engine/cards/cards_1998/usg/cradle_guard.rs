// Generated from the card store by `just card header`: notes go below the end marker.
//! Cradle Guard {1}{G}{G}
//! Creature — Treefolk, 4/4
//!
//! Trample
//! Echo {1}{G}{G} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Phase draft 063d8ebe462f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CradleGuard
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::echo(mana("{1}{G}{G}"))])
    .card();
