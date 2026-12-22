// Generated from the card store by `just card header`: notes go below the end marker.
//! Citadel Castellan {1}{G}{W}
//! Creature — Human Knight, 2/3
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! Renown 2 (When this creature deals combat damage to a player, if it isn't renowned, put two
//! +1/+1 counters on it and it becomes renowned.)
// End of the generated card header.
// Phase draft 2732bba2cd12: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CitadelCastellan
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::renown(2)])
    .card();
