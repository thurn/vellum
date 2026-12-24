// Generated from the card store by `just card header`: notes go below the end marker.
//! Mossbeard Ancient {5}{G}{G}
//! Creature — Treefolk, 7/7
//!
//! Trample
//! When this creature enters, you gain 5 life.
// End of the generated card header.
// Provisional (unread 8c1fbb168d42, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MossbeardAncient
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&gain_life(you(), 5))])
    .card();
