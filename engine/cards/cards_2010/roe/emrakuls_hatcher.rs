// Generated from the card store by `just card header`: notes go below the end marker.
//! Emrakul's Hatcher {4}{R}
//! Creature — Eldrazi Drone, 3/3
//!
//! When this creature enters, create three 0/1 colorless Eldrazi Spawn creature tokens. They have
//! "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (unread c3905ce6d546, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

pub static CARD: CardDef = Printed::EmrakulsHatcher
    .abilities(&[when_enters(&create_tokens(you(), &ELDRAZI_SPAWN, 3))])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
