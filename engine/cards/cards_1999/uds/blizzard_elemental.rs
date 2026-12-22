// Generated from the card store by `just card header`: notes go below the end marker.
//! Blizzard Elemental {5}{U}{U}
//! Creature — Elemental, 5/5
//!
//! Flying
//! {3}{U}: Untap this creature.
// End of the generated card header.
// Phase draft 1eaff525b8fa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlizzardElemental
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&Effect::Untap(this()))])
    .card();
