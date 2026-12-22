// Generated from the card store by `just card header`: notes go below the end marker.
//! Gluttonous Slug {1}{B}
//! Creature — Slug Horror, 0/3
//!
//! Menace
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Phase draft 43f2f3b0ece2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GluttonousSlug
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::evolve()])
    .card();
