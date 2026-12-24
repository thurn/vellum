// Generated from the card store by `just card header`: notes go below the end marker.
//! Eyeless Watcher {3}{G}
//! Creature — Eldrazi Drone, 1/1
//!
//! Devoid (This card has no color.)
//! When this creature enters, create two 1/1 colorless Eldrazi Scion creature tokens. They have
//! "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (unread a89baf5f5f96, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SCION;

pub static CARD: CardDef = Printed::EyelessWatcher
    .keywords(Keywords::DEVOID)
    .abilities(&[when_enters(&create_tokens(you(), &ELDRAZI_SCION, 2))])
    .card()
    .creating(&[&ELDRAZI_SCION]);
