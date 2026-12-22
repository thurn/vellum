// Generated from the card store by `just card header`: notes go below the end marker.
//! Rendclaw Trow {2}{B/G}
//! Creature — Troll, 2/2
//!
//! Wither (This deals damage to creatures in the form of -1/-1 counters.)
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Phase draft 3385409f79f0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RendclawTrow
    .keywords(Keywords::WITHER)
    .abilities(&[Ability::persist()])
    .card();
