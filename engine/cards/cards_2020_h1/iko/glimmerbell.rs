// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimmerbell {1}{U}
//! Creature — Elemental Jellyfish, 1/3
//!
//! Flying
//! {1}{U}: Untap this creature.
// End of the generated card header.
// Phase draft 42e7edd59241: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Glimmerbell
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&Effect::Untap(this()))])
    .card();
