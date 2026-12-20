// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrier of Bones {B}
//! Creature — Skeleton Wall, 0/3
//!
//! Defender
//! When this creature enters, surveil 1. (Look at the top card of your library. You may put that
//! card into your graveyard.)
// End of the generated card header.
// Phase draft d9fdbc1f370f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarrierOfBones
    .keywords(Keywords::DEFENDER)
    .abilities(&[when_enters(&surveil(you(), 1))])
    .card();
