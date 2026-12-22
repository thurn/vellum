// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolverine Pack {2}{G}{G}
//! Creature — Wolverine, 2/4
//!
//! Rampage 2 (Whenever this creature becomes blocked, it gets +2/+2 until end of turn for each
//! creature blocking it beyond the first.)
// End of the generated card header.
// Phase draft ba673ddec220: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WolverinePack
    .abilities(&[Ability::rampage(2)])
    .card();
