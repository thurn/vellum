// Generated from the card store by `just card header`: notes go below the end marker.
//! Silvos, Rogue Elemental {3}{G}{G}{G}
//! Legendary Creature — Elemental, 8/5
//!
//! Trample
//! {G}: Regenerate Silvos.
// End of the generated card header.
// Phase draft c13c1b93f44b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilvosRogueElemental
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this()))])
    .card();
