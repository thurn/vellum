// Generated from the card store by `just card header`: notes go below the end marker.
//! A.I.M. Synthoids {2}
//! Artifact Creature — Robot Villain, 1/3
//!
//! When this creature enters, surveil 2. (Look at the top two cards of your library, then put any
//! number of them into your graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (unread 95eddaf9a5d5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AIMSynthoids
    .abilities(&[when_enters(&surveil(you(), 2))])
    .card();
