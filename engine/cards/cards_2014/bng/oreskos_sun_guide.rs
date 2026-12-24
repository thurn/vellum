// Generated from the card store by `just card header`: notes go below the end marker.
//! Oreskos Sun Guide {1}{W}
//! Creature — Cat Monk, 2/2
//!
//! Inspired — Whenever this creature becomes untapped, you gain 2 life.
// End of the generated card header.
// Provisional (unread 77b27caf2dcf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OreskosSunGuide
    .abilities(&[Ability::triggered(&Trigger::BECOMES_UNTAPPED)
        .inspired()
        .effect(&gain_life(you(), 2))])
    .card();
