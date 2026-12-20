// Generated from the card store by `just card header`: notes go below the end marker.
//! River Boa {1}{G}
//! Creature — Snake, 2/1
//!
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! {G}: Regenerate this creature.
// End of the generated card header.
// Phase draft 8eb8a09fc492: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverBoa
    .keywords(Keywords::ISLANDWALK)
    .abilities(&[Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this()))])
    .card();
