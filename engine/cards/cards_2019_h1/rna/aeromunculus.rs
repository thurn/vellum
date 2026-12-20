// Generated from the card store by `just card header`: notes go below the end marker.
//! Aeromunculus {1}{G}{U}
//! Creature — Homunculus Mutant, 2/3
//!
//! Flying
//! {2}{G}{U}: Adapt 1. (If this creature has no +1/+1 counters on it, put a +1/+1 counter on it.)
// End of the generated card header.
// Phase draft a3b64adba8d0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Aeromunculus
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}{U}"))).effect(&Effect::Adapt(1))])
    .card();
