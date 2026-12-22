// Generated from the card store by `just card header`: notes go below the end marker.
//! Uktabi Drake {G}
//! Creature — Drake, 2/1
//!
//! Flying, haste
//! Echo {1}{G}{G} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Phase draft d22526ead058: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UktabiDrake
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::echo(mana("{1}{G}{G}"))])
    .card();
