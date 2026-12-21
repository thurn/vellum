// Generated from the card store by `just card header`: notes go below the end marker.
//! Screeching Harpy {2}{B}{B}
//! Creature — Harpy Beast, 2/2
//!
//! Flying
//! {1}{B}: Regenerate this creature.
// End of the generated card header.
// Phase draft 409e72213c5a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScreechingHarpy
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this()))])
    .card();
