// Generated from the card store by `just card header`: notes go below the end marker.
//! Eldrazi Skyspawner {2}{U}
//! Creature — Eldrazi Drone, 2/1
//!
//! Devoid (This card has no color.)
//! Flying
//! When this creature enters, create a 1/1 colorless Eldrazi Scion creature token. It has
//! "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (unread 91ef6655e4e3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SCION;

pub static CARD: CardDef = Printed::EldraziSkyspawner
    .keywords(Keywords::DEVOID.union(Keywords::FLYING))
    .abilities(&[when_enters(&create_tokens(you(), &ELDRAZI_SCION, 1))])
    .card()
    .creating(&[&ELDRAZI_SCION]);
