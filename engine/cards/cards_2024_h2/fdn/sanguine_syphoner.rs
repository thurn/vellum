// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanguine Syphoner {1}{B}
//! Creature — Vampire Warlock, 1/3
//!
//! Whenever this creature attacks, each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanguineSyphoner
    .abilities(&[whenever_attacks(&sequence(&[
        lose_life(each_opponent(), 1),
        gain_life(you(), 1),
    ]))])
    .card();
