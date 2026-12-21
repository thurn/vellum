// Generated from the card store by `just card header`: notes go below the end marker.
//! Uthden Troll {2}{R}
//! Creature — Troll, 2/2
//!
//! {R}: Regenerate this creature.
// End of the generated card header.
// Phase draft d78bcc46d1b7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UthdenTroll
    .abilities(&[Ability::activated(Cost::mana(mana("{R}"))).effect(&regenerate(this()))])
    .card();
