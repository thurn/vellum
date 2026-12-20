// Generated from the card store by `just card header`: notes go below the end marker.
//! Granitic Titan {4}{R}{R}
//! Creature — Elemental, 5/4
//!
//! Menace
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 804ebc0c4d24: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraniticTitan
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
