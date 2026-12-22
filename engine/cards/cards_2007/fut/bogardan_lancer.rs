// Generated from the card store by `just card header`: notes go below the end marker.
//! Bogardan Lancer {1}{R}
//! Creature — Human Knight, 1/1
//!
//! Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1
//! counter on it.)
//! Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets
//! -1/-1 until end of turn.)
// End of the generated card header.
// Phase draft 65071202dffb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BogardanLancer
    .keywords(Keywords::FLANKING)
    .abilities(&[Ability::bloodthirst(1), Ability::flanking()])
    .card();
