// Generated from the card store by `just card header`: notes go below the end marker.
//! Scab-Clan Mauler {R}{G}
//! Creature — Human Berserker, 1/1
//!
//! Bloodthirst 2 (If an opponent was dealt damage this turn, this creature enters with two +1/+1
//! counters on it.)
//! Trample
// End of the generated card header.
// Phase draft 632447b18a72: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScabClanMauler
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::bloodthirst(2)])
    .card();
