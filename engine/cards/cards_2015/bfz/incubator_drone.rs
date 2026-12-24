// Generated from the card store by `just card header`: notes go below the end marker.
//! Incubator Drone {3}{U}
//! Creature — Eldrazi Drone, 2/3
//!
//! Devoid (This card has no color.)
//! When this creature enters, create a 1/1 colorless Eldrazi Scion creature token. It has
//! "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (unread 5588064b9ac0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SCION;

pub static CARD: CardDef = Printed::IncubatorDrone
    .keywords(Keywords::DEVOID)
    .abilities(&[when_enters(&create_tokens(you(), &ELDRAZI_SCION, 1))])
    .card()
    .creating(&[&ELDRAZI_SCION]);
