// Generated from the card store by `just card header`: notes go below the end marker.
//! Hill Giant Herdgorger {4}{G}{G}
//! Creature — Giant, 7/6
//!
//! When this creature enters, you gain 3 life.
// End of the generated card header.
// Phase draft 390454eafe27: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HillGiantHerdgorger
    .abilities(&[when_enters(&gain_life(you(), 3))])
    .card();
