// Generated from the card store by `just card header`: notes go below the end marker.
//! Appendage Amalgam {2}{B}
//! Enchantment Creature — Horror, 3/2
//!
//! Flash
//! Whenever this creature attacks, surveil 1. (Look at the top card of your library. You may put it
//! into your graveyard.)
// End of the generated card header.
// Phase draft 81e8c47fb201: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AppendageAmalgam
    .keywords(Keywords::FLASH)
    .abilities(&[whenever_attacks(&surveil(you(), 1))])
    .card();
