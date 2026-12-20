// Generated from the card store by `just card header`: notes go below the end marker.
//! Horned Troll {2}{G}
//! Creature — Troll, 2/2
//!
//! {G}: Regenerate this creature.
// End of the generated card header.
// Phase draft 9301773ee9fa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HornedTroll
    .abilities(&[Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this()))])
    .card();
