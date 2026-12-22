// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunding Gjornersen {3}{W}{U}{U}
//! Legendary Creature — Human Warrior, 5/4
//!
//! Rampage 1 (Whenever this creature becomes blocked, it gets +1/+1 until end of turn for each
//! creature blocking it beyond the first.)
// End of the generated card header.
// Phase draft 479faf334da9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HundingGjornersen
    .abilities(&[Ability::rampage(1)])
    .card();
