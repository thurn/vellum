// Generated from the card store by `just card header`: notes go below the end marker.
//! Brood Monitor {4}{G}{G}
//! Creature — Eldrazi Drone, 3/3
//!
//! Devoid (This card has no color.)
//! When this creature enters, create three 1/1 colorless Eldrazi Scion creature tokens. They have
//! "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (unread baff12360ff3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SCION;

pub static CARD: CardDef = Printed::BroodMonitor
    .keywords(Keywords::DEVOID)
    .abilities(&[when_enters(&create_tokens(you(), &ELDRAZI_SCION, 3))])
    .card()
    .creating(&[&ELDRAZI_SCION]);
