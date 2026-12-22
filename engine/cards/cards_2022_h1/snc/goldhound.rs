// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldhound {R}
//! Artifact Creature — Treasure Dog, 1/1
//!
//! First strike
//! Menace (This creature can't be blocked except by two or more creatures.)
//! {T}, Sacrifice this creature: Add one mana of any color.
// End of the generated card header.
// Phase draft 618cd45d5478: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Goldhound
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::MENACE))
    .abilities(&[Ability::mana(tap_and_sacrifice(), ManaSet::any_color(1))])
    .card();
