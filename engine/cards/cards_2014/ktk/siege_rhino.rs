// Generated from the card store by `just card header`: notes go below the end marker.
//! Siege Rhino {1}{W}{B}{G}
//! Creature — Rhino, 4/5
//!
//! Trample
//! When this creature enters, each opponent loses 3 life and you gain 3 life.
// End of the generated card header.
// Provisional (unread 8f0cc616bb75, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SiegeRhino
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&sequence(&[
        lose_life(each_opponent(), 3),
        gain_life(you(), 3),
    ]))])
    .card();
