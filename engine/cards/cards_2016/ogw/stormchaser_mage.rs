// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormchaser Mage {U}{R}
//! Creature — Human Wizard, 1/3
//!
//! Flying, haste
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Phase draft 18482ee9bc92: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormchaserMage
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::prowess()])
    .card();
