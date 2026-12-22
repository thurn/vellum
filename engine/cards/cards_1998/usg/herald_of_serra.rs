// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of Serra {2}{W}{W}
//! Creature — Angel, 3/4
//!
//! Flying, vigilance
//! Echo {2}{W}{W} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Phase draft a65dd5b00121: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeraldOfSerra
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::echo(mana("{2}{W}{W}"))])
    .card();
