// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerathi Berserker {2}{R}{R}{R}
//! Creature — Human Berserker, 2/4
//!
//! Rampage 3 (Whenever this creature becomes blocked, it gets +3/+3 until end of turn for each
//! creature blocking it beyond the first.)
// End of the generated card header.
// Phase draft 4c4faba5b398: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AerathiBerserker
    .abilities(&[Ability::rampage(3)])
    .card();
