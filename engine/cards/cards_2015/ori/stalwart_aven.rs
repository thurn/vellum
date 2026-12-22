// Generated from the card store by `just card header`: notes go below the end marker.
//! Stalwart Aven {2}{W}
//! Creature — Bird Soldier, 1/3
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1
//! counter on it and it becomes renowned.)
// End of the generated card header.
// Phase draft 25af9063f52f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StalwartAven
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::renown(1)])
    .card();
