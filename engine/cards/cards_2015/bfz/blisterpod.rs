// Generated from the card store by `just card header`: notes go below the end marker.
//! Blisterpod {G}
//! Creature — Eldrazi Drone, 1/1
//!
//! Devoid (This card has no color.)
//! When this creature dies, create a 1/1 colorless Eldrazi Scion creature token. It has "Sacrifice
//! this token: Add {C}."
// End of the generated card header.
// Provisional (unread 2d35242beb8b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SCION;

pub static CARD: CardDef = Printed::Blisterpod
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(
        you(),
        &ELDRAZI_SCION,
        1,
    ))])
    .card()
    .creating(&[&ELDRAZI_SCION]);
