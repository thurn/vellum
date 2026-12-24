// Generated from the card store by `just card header`: notes go below the end marker.
//! Boulderborn Dragon {5}
//! Artifact Creature — Dragon, 3/3
//!
//! Flying, vigilance
//! Whenever this creature attacks, surveil 1. (Look at the top card of your library. You may put it
//! into your graveyard.)
// End of the generated card header.
// Provisional (unread 1e6553249571, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoulderbornDragon
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[whenever_attacks(&surveil(you(), 1))])
    .card();
