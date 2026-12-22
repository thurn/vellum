// Generated from the card store by `just card header`: notes go below the end marker.
//! Balduvian War-Makers {4}{R}
//! Creature — Human Barbarian, 3/3
//!
//! Haste
//! Rampage 1 (Whenever this creature becomes blocked, it gets +1/+1 until end of turn for each
//! creature blocking it beyond the first.)
// End of the generated card header.
// Phase draft 49dd646cd87e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalduvianWarMakers
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::rampage(1)])
    .card();
