// Generated from the card store by `just card header`: notes go below the end marker.
//! Crocanura {2}{G}
//! Creature — Crocodile Frog, 1/3
//!
//! Reach (This creature can block creatures with flying.)
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Phase draft a5dc559f4f96: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Crocanura
    .keywords(Keywords::REACH)
    .abilities(&[Ability::evolve()])
    .card();
