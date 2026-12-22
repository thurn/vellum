// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudfin Raptor {U}
//! Creature — Bird Mutant, 0/1
//!
//! Flying
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Phase draft 81f805d53c6e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloudfinRaptor
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::evolve()])
    .card();
