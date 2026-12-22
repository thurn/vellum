// Generated from the card store by `just card header`: notes go below the end marker.
//! Ichorspit Basilisk {2}{G}
//! Creature — Phyrexian Basilisk, 1/3
//!
//! Deathtouch
//! Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
// End of the generated card header.
// Phase draft 5dbb7072bdfd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IchorspitBasilisk
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::toxic(1)])
    .card();
