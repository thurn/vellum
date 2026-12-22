// Generated from the card store by `just card header`: notes go below the end marker.
//! Battering Krasis {2}{G}
//! Creature — Shark Beast, 2/1
//!
//! Trample
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Phase draft 4ba8aae037cc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BatteringKrasis
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::evolve()])
    .card();
