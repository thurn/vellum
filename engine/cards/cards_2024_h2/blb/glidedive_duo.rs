// Generated from the card store by `just card header`: notes go below the end marker.
//! Glidedive Duo {4}{B}
//! Creature — Bat Lizard, 3/3
//!
//! Flying
//! When this creature enters, each opponent loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlidediveDuo
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        lose_life(each_opponent(), 2),
        gain_life(you(), 2),
    ]))])
    .card();
