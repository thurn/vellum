// Generated from the card store by `just card header`: notes go below the end marker.
//! Shambleshark {G}{U}
//! Creature — Shark Crab, 2/1
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Phase draft 093037724150: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shambleshark
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::evolve()])
    .card();
