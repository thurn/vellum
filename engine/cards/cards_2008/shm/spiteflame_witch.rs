// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiteflame Witch {1}{B/R}
//! Creature — Elemental Shaman, 2/1
//!
//! {B}{R}: Each player loses 1 life.
// End of the generated card header.
// Phase draft ad5cad63b978: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiteflameWitch
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}{R}"))).effect(&lose_life(each_player(), 1))
    ])
    .card();
