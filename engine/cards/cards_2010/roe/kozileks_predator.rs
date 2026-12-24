// Generated from the card store by `just card header`: notes go below the end marker.
//! Kozilek's Predator {3}{G}
//! Creature — Eldrazi Drone, 3/3
//!
//! When this creature enters, create two 0/1 colorless Eldrazi Spawn creature tokens. They have
//! "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (unread a83553209bf4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

pub static CARD: CardDef = Printed::KozileksPredator
    .abilities(&[when_enters(&create_tokens(you(), &ELDRAZI_SPAWN, 2))])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
