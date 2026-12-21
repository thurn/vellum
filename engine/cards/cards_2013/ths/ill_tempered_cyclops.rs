// Generated from the card store by `just card header`: notes go below the end marker.
//! Ill-Tempered Cyclops {3}{R}
//! Creature — Cyclops, 3/3
//!
//! Trample
//! {5}{R}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it
//! becomes monstrous.)
// End of the generated card header.
// Phase draft be5e84e68188: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllTemperedCyclops
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::activated(Cost::mana(mana("{5}{R}"))).effect(&monstrosity(3))])
    .card();
