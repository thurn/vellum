// Generated from the card store by `just card header`: notes go below the end marker.
//! Gluttonous Cyclops {5}{R}
//! Creature — Cyclops, 5/4
//!
//! {5}{R}{R}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and
//! it becomes monstrous.)
// End of the generated card header.
// Phase draft 7f8a81e8e8f2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GluttonousCyclops
    .abilities(&[Ability::activated(Cost::mana(mana("{5}{R}{R}"))).effect(&monstrosity(3))])
    .card();
