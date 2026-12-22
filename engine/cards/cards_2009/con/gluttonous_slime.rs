// Generated from the card store by `just card header`: notes go below the end marker.
//! Gluttonous Slime {2}{G}
//! Creature — Ooze, 2/2
//!
//! Flash
//! Devour 1 (As this creature enters, you may sacrifice any number of creatures. It enters with
//! that many +1/+1 counters on it.)
// End of the generated card header.
// Phase draft 95c5923556eb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GluttonousSlime
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::devour(1)])
    .card();
