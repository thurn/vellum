// Generated from the card store by `just card header`: notes go below the end marker.
//! Manor Skeleton {1}{B}
//! Creature — Skeleton, 1/1
//!
//! Haste
//! {1}{B}: Regenerate this creature.
// End of the generated card header.
// Phase draft 3ae9908ec71e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManorSkeleton
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this()))])
    .card();
