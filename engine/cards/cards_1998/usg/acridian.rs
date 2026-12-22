// Generated from the card store by `just card header`: notes go below the end marker.
//! Acridian {1}{G}
//! Creature — Insect, 2/4
//!
//! Echo {1}{G} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Phase draft d2f1cff16d11: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Acridian
    .abilities(&[Ability::echo(mana("{1}{G}"))])
    .card();
