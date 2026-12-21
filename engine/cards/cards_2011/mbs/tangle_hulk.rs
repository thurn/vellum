// Generated from the card store by `just card header`: notes go below the end marker.
//! Tangle Hulk {5}
//! Artifact Creature — Phyrexian Beast, 5/3
//!
//! {2}{G}: Regenerate this creature.
// End of the generated card header.
// Phase draft 341d8e4c3c85: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TangleHulk
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&regenerate(this()))])
    .card();
