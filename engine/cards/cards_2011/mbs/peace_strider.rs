// Generated from the card store by `just card header`: notes go below the end marker.
//! Peace Strider {4}
//! Artifact Creature — Construct, 3/3
//!
//! When this creature enters, you gain 3 life.
// End of the generated card header.
// Provisional (unread e9b37b4b6831, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PeaceStrider
    .abilities(&[when_enters(&gain_life(you(), 3))])
    .card();
