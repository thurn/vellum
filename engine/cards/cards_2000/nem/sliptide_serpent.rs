// Generated from the card store by `just card header`: notes go below the end marker.
//! Sliptide Serpent {4}{U}{U}
//! Creature — Serpent, 4/4
//!
//! {3}{U}: Return this creature to its owner's hand.
// End of the generated card header.
// Phase draft 8c80d7321f74: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SliptideSerpent
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&return_to_hand(this()))])
    .card();
