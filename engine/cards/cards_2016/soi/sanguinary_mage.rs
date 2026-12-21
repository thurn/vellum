// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanguinary Mage {1}{R}
//! Creature — Vampire Wizard, 1/3
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Phase draft f96214a68f4e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanguinaryMage
    .abilities(&[Ability::prowess()])
    .card();
