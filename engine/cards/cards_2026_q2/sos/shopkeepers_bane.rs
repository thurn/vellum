// Generated from the card store by `just card header`: notes go below the end marker.
//! Shopkeeper's Bane {2}{G}
//! Creature — Badger Pest, 4/2
//!
//! Trample
//! Whenever this creature attacks, you gain 2 life.
// End of the generated card header.
// Phase draft b81de5408edc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShopkeepersBane
    .keywords(Keywords::TRAMPLE)
    .abilities(&[whenever_attacks(&gain_life(you(), 2))])
    .card();
