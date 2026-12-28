// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindseeker Oculus {2}{U}
//! Creature — Homunculus, 2/1
//!
//! When this creature enters, empower Jace 4. (Put four loyalty counters on a Jace token you
//! control. If you don't control one, first create a blue Jace planeswalker token with "[−1]:
//! Surveil 1" and "[−3]: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindseekerOculus
    .abilities(&[when_enters(&empower_jace(Amount::Fixed(4)))])
    .card()
    .creating(&[&JACE_TOKEN]);
