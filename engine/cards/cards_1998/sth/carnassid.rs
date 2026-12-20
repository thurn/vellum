// Generated from the card store by `just card header`: notes go below the end marker.
//! Carnassid {4}{G}{G}
//! Creature — Beast, 5/4
//!
//! Trample
//! {1}{G}: Regenerate this creature.
// End of the generated card header.
// Phase draft 12185773fa8e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Carnassid
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(this()))])
    .card();
