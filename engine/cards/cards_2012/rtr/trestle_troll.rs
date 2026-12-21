// Generated from the card store by `just card header`: notes go below the end marker.
//! Trestle Troll {1}{B}{G}
//! Creature — Troll, 1/4
//!
//! Defender
//! Reach (This creature can block creatures with flying.)
//! {1}{B}{G}: Regenerate this creature.
// End of the generated card header.
// Phase draft 0e1180452138: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrestleTroll
    .keywords(Keywords::DEFENDER.union(Keywords::REACH))
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}{G}"))).effect(&regenerate(this()))])
    .card();
