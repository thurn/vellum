// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhox Maulers {4}{G}
//! Creature — Rhino Soldier, 4/4
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! Renown 2 (When this creature deals combat damage to a player, if it isn't renowned, put two
//! +1/+1 counters on it and it becomes renowned.)
// End of the generated card header.
// Phase draft 812097ee68d2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhoxMaulers
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::renown(2)])
    .card();
