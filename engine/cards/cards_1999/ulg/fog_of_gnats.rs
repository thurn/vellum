// Generated from the card store by `just card header`: notes go below the end marker.
//! Fog of Gnats {B}{B}
//! Creature — Insect, 1/1
//!
//! Flying
//! {B}: Regenerate this creature.
// End of the generated card header.
// Phase draft 7e0d46024fca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FogOfGnats
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
