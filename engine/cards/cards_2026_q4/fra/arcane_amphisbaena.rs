// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Amphisbaena {1}{G}
//! Creature — Snake, 1/1
//!
//! Deathtouch
//! When this creature enters, empower Jace 2. (Put two loyalty counters on a Jace token you
//! control. If you don't control one, first create a blue Jace planeswalker token with "[−1]:
//! Surveil 1" and "[−3]: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcaneAmphisbaena
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[when_enters(&empower_jace(Amount::Fixed(2)))])
    .card()
    .creating(&[&JACE_TOKEN]);
