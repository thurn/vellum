// Generated from the card store by `just card header`: notes go below the end marker.
//! Jungle Troll {1}{R}{G}
//! Creature — Troll, 2/1
//!
//! {R}: Regenerate this creature.
//! {G}: Regenerate this creature.
// End of the generated card header.
// Phase draft 557a8ab4ae41: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JungleTroll
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&regenerate(this())),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this())),
    ])
    .card();
